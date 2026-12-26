import { expect, test, type Page } from '@playwright/test';
import { PASSWORD_DPD, buatAkunDpd, masuk, masukSebagaiAdmin, pilihDariDaftar } from './bantuan';

/** Akhiran unik per jalan, karena database e2e tidak dikosongkan di antara jalan. */
const AKHIRAN = Date.now().toString(36);

async function namaUnduhan(page: Page, tombol: string): Promise<string> {
    const unduhan = page.waitForEvent('download');
    await page.getByRole('link', { name: tombol }).click();
    return (await unduhan).suggestedFilename();
}

test.describe('LAP-01 s.d. LAP-03 laporan Excel oleh Admin', () => {
    test('Admin mengunduh Laporan Pusat mingguan dan Laporan Daerah', async ({ page }) => {
        await masukSebagaiAdmin(page);
        await page.getByRole('link', { name: 'Laporan' }).click();
        await expect(page.getByRole('heading', { name: 'Laporan', exact: true })).toBeVisible();
        await page.getByLabel('Mingguan').check();
        await page.getByLabel('Tanggal dalam minggu itu').fill('10-12-2026');

        expect(await namaUnduhan(page, 'Unduh Laporan Pusat')).toBe(
            'laporan-pusat-2026-12-07..2026-12-13.xlsx',
        );
        await pilihDariDaftar(page, 'Tambah kab/kota', 'Kabupaten Malang');
        expect(await namaUnduhan(page, 'Unduh Laporan Daerah')).toMatch(
            /^laporan-daerah-\d{4}-semua\.xlsx$/,
        );
        expect(await namaUnduhan(page, 'Unduh Laporan Penitipan')).toBe(
            'laporan-penitipan-2026-12-07..2026-12-13.xlsx',
        );
    });
});

/** Admin membuat akun DPD Kabupaten Malang, keluar, lalu DPD itu masuk. */
async function masukSebagaiDpdBaru(page: Page): Promise<void> {
    const username = `dpd-lap-${AKHIRAN}`;
    await masukSebagaiAdmin(page);
    await page.getByRole('link', { name: 'Kelola akun' }).click();
    await buatAkunDpd(page, username);
    await page.getByRole('button', { name: 'Keluar' }).click();
    await masuk(page, username, PASSWORD_DPD);
    await page.waitForURL((alamat) => alamat.pathname === '/');
}

test.describe('LAP-02 laporan Excel oleh DPD', () => {
    test('DPD hanya melihat Laporan Daerah untuk kab/kotanya', async ({ page }) => {
        await masukSebagaiDpdBaru(page);
        await page.getByRole('link', { name: 'Laporan' }).click();
        await expect(page.getByText('Kab/kota: Kabupaten Malang')).toBeVisible();
        await expect(page.getByRole('link', { name: 'Unduh Laporan Pusat' })).toHaveCount(0);
        await expect(page.getByRole('link', { name: 'Unduh Laporan Penitipan' })).toHaveCount(0);
        expect(await namaUnduhan(page, 'Unduh Laporan Daerah')).toMatch(
            /^laporan-daerah-\d{4}-semua\.xlsx$/,
        );
    });
});
