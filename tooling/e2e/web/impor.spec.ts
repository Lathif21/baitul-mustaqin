import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';

/** Lembar karangan: 7 baris terbaca dan 3 baris gagal (lihat fixtures/impor/README.md). */
const LEMBAR = readFileSync(
    new URL('../../../fixtures/impor/data-lama-sintetis.xlsx', import.meta.url),
);

/** Job antrean berjalan di worker terpisah; halaman memuat ulang tiap 2 detik. */
const BATAS_BACA_MS = 20_000;

async function unggahLembar(page: Page): Promise<void> {
    await page.getByRole('link', { name: 'Impor data lama' }).click();
    await page.getByLabel(/File Excel/).setInputFiles({
        name: 'data-lama-sintetis.xlsx',
        mimeType: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
        buffer: LEMBAR,
    });
    await page.getByRole('button', { name: 'Unggah dan baca' }).click();
}

test.describe('IMP-01 dan IMP-02 unggah file data lama', () => {
    test('Admin mengunggah file lalu melihat kemajuan dan baris gagal', async ({ page }) => {
        await masukSebagaiAdmin(page);
        await unggahLembar(page);

        await expect(page.getByRole('heading', { name: 'Kemajuan impor' })).toBeVisible();
        const status = page.getByRole('status');
        await expect(status).toHaveText('Selesai membaca 11 baris', { timeout: BATAS_BACA_MS });
        const tanpaNama = page.getByRole('row').filter({ hasText: 'Kolom nama kosong.' });
        await expect(tanpaNama).toHaveCount(1);
        await expect(page.getByText('Ada lebih dari satu tanggal masuk.')).toBeVisible();
        await expect(page.getByText(/Jenis kelamin tidak dikenal/)).toBeVisible();
        const perluDilengkapi = page.getByText('Tanggal lahir perlu dilengkapi').locator('+ dd');
        await expect(perluDilengkapi).toHaveText('1');
    });
});

/** Admin memilih saran terdekat untuk teks salah ketik KAB MALNG (IMP-03). */
async function pilihSaranUntukKabMalng(page: Page): Promise<void> {
    await page.getByRole('link', { name: 'Cocokkan kab/kota' }).click();
    const baris = page.getByRole('row').filter({ hasText: 'KAB MALNG' });
    await baris.getByRole('link', { name: 'Pilih kab/kota' }).click();
    await page.getByRole('button', { name: 'Kabupaten Malang, Jawa Timur' }).click();

    await expect(page.getByText('Kab/kota tersimpan.')).toBeVisible();
    const cocok = page.getByRole('row').filter({ hasText: 'KAB MALNG' });
    await expect(cocok).toContainText('Kabupaten Malang');
    await expect(cocok).toContainText('Admin');
}

/** Admin menyimpan batch ke data santri lalu menunggu job selesai (IMP-04 s.d. IMP-06). */
async function simpanKeDataSantri(page: Page, halamanBatch: string): Promise<void> {
    await page.goto(halamanBatch);
    await page.getByRole('button', { name: 'Simpan ke data santri' }).click();
    await expect(page.getByText('Penyimpanan ke data santri dimulai.')).toBeVisible();
    const statusBatch = page.getByText('Status', { exact: true }).locator('+ dd');
    await expect(statusBatch).toHaveText('Perlu ditinjau', { timeout: BATAS_BACA_MS });
}

/** File yang sama diunggah dan disimpan lagi: santri lama diperbarui, bukan ditambah (IMP-07). */
async function imporUlang(page: Page): Promise<void> {
    await page.goto('/');
    await unggahLembar(page);
    const status = page.getByRole('status');
    await expect(status).toHaveText('Selesai membaca 11 baris', { timeout: BATAS_BACA_MS });
    await simpanKeDataSantri(page, page.url());

    await expect(page.getByText('Santri baru').locator('+ dd')).toHaveText('0');
    await expect(page.getByText('Santri diperbarui').locator('+ dd')).toHaveText('6');
}

// Satu alur: keputusan kab/kota berlaku untuk semua batch, jadi tes paralel lain tidak boleh
// memutuskan KAB MALNG lebih dulu.
test.describe('IMP-03 s.d. IMP-07 pencocokan kab/kota lalu simpan ke data santri', () => {
    test('Admin memilih saran terdekat lalu menyimpan batch', async ({ page }) => {
        await masukSebagaiAdmin(page);
        await unggahLembar(page);
        const status = page.getByRole('status');
        await expect(status).toHaveText('Selesai membaca 11 baris', { timeout: BATAS_BACA_MS });
        const halamanBatch = page.url();

        await pilihSaranUntukKabMalng(page);
        await simpanKeDataSantri(page, halamanBatch);

        // Data wilayah e2e lengkap: NIK Ahmad dan Budi lolos, empat santri lain perlu dicek.
        await expect(page.getByText('Santri baru').locator('+ dd')).toHaveText('2');
        await expect(page.getByText('Santri perlu dicek').locator('+ dd')).toHaveText('4');
        await expect(page.getByRole('link', { name: 'Lihat profil' })).toHaveCount(4);

        await imporUlang(page);
    });
});
