import { expect, test } from '@playwright/test';
import { PASSWORD_DPD, buatAkunDpd, masuk, masukSebagaiAdmin } from './bantuan';

test.describe('AUTH-02 kelola akun', () => {
    test('Admin membuat akun DPD lalu menonaktifkannya', async ({ page, browser }) => {
        await masukSebagaiAdmin(page);
        await page.getByRole('link', { name: 'Kelola akun' }).click();
        await buatAkunDpd(page, 'dpd-e2e');

        const baris = page.getByRole('row', { name: /dpd-e2e/ });
        await expect(page.getByRole('status')).toHaveText('Akun dibuat.');
        await expect(baris).toContainText('DPD Kabupaten Malang');
        await baris.getByRole('button', { name: 'Nonaktifkan' }).click();
        await expect(baris).toContainText('Nonaktif');

        const halamanDpd = await (await browser.newContext()).newPage();
        await masuk(halamanDpd, 'dpd-e2e', PASSWORD_DPD);
        await expect(halamanDpd.getByText('Username atau password salah.')).toBeVisible();
    });
});
