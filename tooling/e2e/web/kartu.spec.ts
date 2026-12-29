import { expect, test } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';
import { bukaProfil, daftarkanSantri, nikUji } from './santri-uji';

/** Dialog cetak browser diganti penanda agar tes tidak tertahan dialog. */
const GANTI_DIALOG_CETAK = 'window.print = () => { window.dialogCetakDibuka = true; };';

test.describe('KRT-01 kartu santri', () => {
    test('Admin membuka kartu dari profil lalu mencetaknya', async ({ page }) => {
        await page.addInitScript({ content: GANTI_DIALOG_CETAK });
        await masukSebagaiAdmin(page);
        const nomor = await daftarkanSantri(page, nikUji(1001));
        await bukaProfil(page, nomor);

        await page.getByRole('link', { name: 'Kartu santri' }).click();
        const kartu = page.getByRole('article', { name: 'Kartu santri' });
        await expect(kartu.getByRole('heading', { name: 'Kartu Santri' })).toBeVisible();
        await expect(kartu).toContainText(nomor);
        await expect(kartu.getByAltText('QR nomor santri')).toBeVisible();
        await page.getByRole('button', { name: 'Cetak' }).click();

        await expect(page.getByRole('status')).toHaveText('Cetak kartu dicatat.');
        expect(await page.evaluate('window.dialogCetakDibuka === true')).toBe(true);
    });
});
