import { expect, test, type Page } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';
import { isianHttp, nikUji } from './santri-uji';

/** Nama khusus tes ini, agar pasangannya tidak tertukar dengan santri dari tes lain. */
const NAMA_KEMBAR = 'Santri Kembar E2E';

/** Mendaftarkan santri bernama kembar lewat HTTP dengan sesi Admin di halaman itu. */
async function daftarkanKembar(page: Page, urut: number): Promise<void> {
    const kue = await page.context().cookies();
    const token = kue.find((satu) => satu.name === 'XSRF-TOKEN')?.value ?? '';
    const jawaban = await page.request.post('/santri', {
        headers: { 'X-XSRF-TOKEN': decodeURIComponent(token) },
        // Kab. Malang: urutan nomor Kota Malang dipakai tes SAN-02 yang berjalan bersamaan.
        multipart: { ...isianHttp(nikUji(urut)), nama: NAMA_KEMBAR, kode_desa: '3507012001' },
    });
    expect(jawaban.ok()).toBe(true);
}

test.describe('SAN-07 calon duplikat', () => {
    test('Admin menggabungkan dua santri bernama dan berlahir sama', async ({ page }) => {
        await masukSebagaiAdmin(page);
        await daftarkanKembar(page, 701);
        await daftarkanKembar(page, 702);

        await page.getByRole('link', { name: 'Calon duplikat' }).click();
        const baris = page.getByRole('row').filter({ hasText: NAMA_KEMBAR });
        await expect(baris).toHaveCount(1);
        await baris.getByRole('link', { name: 'Bandingkan' }).click();
        await page.getByRole('radio', { name: /^Santri pertama:/ }).check();
        await page.getByRole('button', { name: 'Gabungkan' }).click();

        await expect(page.getByRole('status')).toHaveText(/Santri digabung\./);
        await expect(page.getByRole('heading', { name: NAMA_KEMBAR })).toBeVisible();
        await page.getByRole('link', { name: 'Calon duplikat' }).click();
        await expect(page.getByRole('row').filter({ hasText: NAMA_KEMBAR })).toHaveCount(0);
    });
});
