import { expect, test, type Page } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';

/** Akhiran unik per jalan, karena database e2e tidak dikosongkan di antara jalan. */
const AKHIRAN = Date.now().toString(36);

test.describe('KMR-01 master kamar', () => {
    test('Admin menambah kamar lalu menonaktifkannya', async ({ page }) => {
        const nomor = `E2E-${AKHIRAN}`;
        await masukSebagaiAdmin(page);
        await page.getByRole('link', { name: 'Kamar' }).click();
        await page.getByRole('link', { name: 'Tambah kamar' }).click();
        await page.getByLabel('Nomor kamar').fill(nomor);
        await page.getByLabel('Putri').check();
        await page.getByRole('button', { name: 'Simpan' }).click();

        await expect(page.getByRole('status')).toHaveText('Kamar ditambahkan.');
        const baris = page.getByRole('row').filter({ hasText: nomor });
        await expect(baris).toContainText('Putri');
        await baris.getByRole('button', { name: 'Nonaktifkan' }).click();

        await expect(page.getByRole('status')).toHaveText('Kamar dinonaktifkan.');
        await expect(baris).toContainText('Nonaktif');
        await expect(baris.getByRole('button', { name: 'Aktifkan' })).toBeVisible();
    });
});

async function tambahKamarPutra(page: Page, nomor: string): Promise<void> {
    await page.goto('/kamar/baru');
    await page.getByLabel('Nomor kamar').fill(nomor);
    await page.getByLabel('Putra').check();
    await page.getByRole('button', { name: 'Simpan' }).click();
    await expect(page.getByRole('status')).toHaveText('Kamar ditambahkan.');
}

test.describe('KMR-02 riwayat penghuni kamar', () => {
    test('Admin membuka riwayat kamar kosong dalam rentang tanggal', async ({ page }) => {
        const nomor = `E2E-R-${AKHIRAN}`;
        await masukSebagaiAdmin(page);
        await tambahKamarPutra(page, nomor);

        const baris = page.getByRole('row').filter({ hasText: nomor });
        await baris.getByRole('link', { name: 'Riwayat' }).click();
        await expect(
            page.getByRole('heading', { name: `Riwayat penghuni kamar ${nomor}` }),
        ).toBeVisible();
        await page.getByLabel('Rentang tanggal').check();
        await page.getByLabel('Dari tanggal').fill('01-12-2026');
        await page.getByLabel('Sampai tanggal').fill('13-12-2026');
        await page.getByRole('button', { name: 'Tampilkan' }).click();

        await expect(page).toHaveURL(/mode=rentang&dari=2026-12-01&sampai=2026-12-13/);
        await expect(page.getByText('Tidak ada penghuni pada waktu itu.')).toBeVisible();
    });
});

test.describe('TTP-05 loker dan jenis barang', () => {
    test('Admin melihat loker putra dan putri', async ({ page }) => {
        await masukSebagaiAdmin(page);
        await page.getByRole('link', { name: 'Loker' }).click();

        await expect(page.getByRole('heading', { name: /Loker putra/ })).toBeVisible();
        await expect(page.getByText('PA-001')).toBeVisible();
        await expect(page.getByText('PI-001')).toBeVisible();
    });

    test('Admin menambah jenis barang', async ({ page }) => {
        const nama = `Barang uji ${AKHIRAN}`;
        await masukSebagaiAdmin(page);
        await page.getByRole('link', { name: 'Jenis barang' }).click();
        await page.getByLabel('Jenis barang baru').fill(nama);
        await page.getByRole('button', { name: 'Tambah' }).click();

        await expect(page.getByRole('status')).toHaveText('Jenis barang ditambahkan.');
        await expect(page.getByRole('cell', { name: nama })).toBeVisible();
        await expect(page.getByLabel('Jenis barang baru')).toHaveValue('');
    });
});
