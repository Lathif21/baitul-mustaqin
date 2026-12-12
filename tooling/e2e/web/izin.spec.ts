import { expect, test, type Page } from '@playwright/test';
import { PASSWORD_DPD, buatAkunDpd, masuk, masukSebagaiAdmin } from './bantuan';
import { bukaProfil, daftarkanSantri, nikUji } from './santri-uji';

/** Admin mendaftarkan santri di Kab. Malang dan membuat akun DPD-nya; DPD lalu masuk. */
async function dpdDenganSantri(page: Page): Promise<string> {
    await masukSebagaiAdmin(page);
    const nomor = await daftarkanSantri(page, nikUji(801));
    await page.getByRole('link', { name: 'Kelola akun' }).click();
    await buatAkunDpd(page, 'dpd-izin-e2e');
    await page.getByRole('button', { name: 'Keluar' }).click();
    await masuk(page, 'dpd-izin-e2e', PASSWORD_DPD);
    await page.waitForURL((alamat) => alamat.pathname === '/');
    return nomor;
}

async function terbitkanDariProfil(page: Page, nomor: string): Promise<void> {
    await bukaProfil(page, nomor);
    await page.getByRole('link', { name: 'Terbitkan izin' }).click();
    await expect(page.getByRole('heading', { name: 'Terbitkan izin' })).toBeVisible();
    await page.getByRole('button', { name: 'Terbitkan izin' }).click();
    await expect(page.getByRole('status')).toHaveText('Izin terbit dan berlaku 30 hari.');
}

test.describe('IZN-01 s.d. IZN-03 izin DPD', () => {
    test('DPD menerbitkan izin, melihatnya di daftar, lalu membatalkannya', async ({ page }) => {
        const nomor = await dpdDenganSantri(page);

        await terbitkanDariProfil(page, nomor);
        await expect(page.getByText('Izin aktif')).toBeVisible();
        await expect(page.getByRole('link', { name: 'Terbitkan izin' })).toHaveCount(0);

        const menu = page.getByRole('navigation', { name: 'Menu utama' });
        await menu.getByRole('link', { name: 'Izin', exact: true }).click();
        const baris = page.getByRole('row').filter({ hasText: nomor });
        await expect(baris).toContainText('Aktif');
        await baris.getByRole('button', { name: 'Batalkan izin' }).click();

        await expect(page.getByRole('status')).toHaveText('Izin dibatalkan.');
        await expect(page.getByRole('link', { name: 'Terbitkan izin' })).toBeVisible();
    });
});
