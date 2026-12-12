import { readFileSync } from 'node:fs';
import { expect, test, type Page } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';

/** Lembar karangan: 5 baris terbaca dan 3 baris gagal (lihat fixtures/impor/README.md). */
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
        await expect(status).toHaveText('Selesai membaca 9 baris', { timeout: BATAS_BACA_MS });
        const tanpaNama = page.getByRole('row').filter({ hasText: 'Kolom nama kosong.' });
        await expect(tanpaNama).toHaveCount(1);
        await expect(page.getByText('Ada lebih dari satu tanggal masuk.')).toBeVisible();
        await expect(page.getByText(/Jenis kelamin tidak dikenal/)).toBeVisible();
        const perluDilengkapi = page.getByText('Tanggal lahir perlu dilengkapi').locator('+ dd');
        await expect(perluDilengkapi).toHaveText('1');
    });
});

test.describe('IMP-03 pencocokan kab/kota manual', () => {
    test('Admin memilih saran terdekat untuk teks yang salah ketik', async ({ page }) => {
        await masukSebagaiAdmin(page);
        await unggahLembar(page);
        const status = page.getByRole('status');
        await expect(status).toHaveText('Selesai membaca 9 baris', { timeout: BATAS_BACA_MS });

        await page.getByRole('link', { name: 'Cocokkan kab/kota' }).click();
        const baris = page.getByRole('row').filter({ hasText: 'KAB MALNG' });
        await baris.getByRole('link', { name: 'Pilih kab/kota' }).click();
        await page.getByRole('button', { name: 'Kabupaten Malang, Jawa Timur' }).click();

        await expect(page.getByText('Kab/kota tersimpan.')).toBeVisible();
        const cocok = page.getByRole('row').filter({ hasText: 'KAB MALNG' });
        await expect(cocok).toContainText('Kabupaten Malang');
        await expect(cocok).toContainText('Admin');
    });
});
