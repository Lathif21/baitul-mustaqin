import { expect, test, type Page } from '@playwright/test';
import { masuk, masukSebagaiAdmin } from './bantuan';

const PASSWORD_DPD = 'password-dpd-sintetis';

async function buatAkunDpd(page: Page, username: string): Promise<void> {
    await page.getByRole('link', { name: 'Tambah akun' }).click();
    await page.getByLabel('Username').fill(username);
    await page.getByLabel('Nama tampilan').fill('DPD Uji E2E');
    await page.getByLabel('Kab/kota DPD').selectOption({ label: 'Kabupaten Malang' });
    await page.getByLabel('Password (minimal 10 karakter)').fill(PASSWORD_DPD);
    await page.getByLabel('Ulangi password').fill(PASSWORD_DPD);
    await page.getByRole('button', { name: 'Simpan' }).click();
}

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
