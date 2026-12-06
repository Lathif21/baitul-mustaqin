import { expect, test } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';
import { USERNAME_ADMIN_E2E } from './siapkan-admin';

test.describe('LOG-04 halaman log aktivitas', () => {
    test('Admin melihat login-nya di log dengan waktu WIB', async ({ page }) => {
        await masukSebagaiAdmin(page);
        await page.getByRole('link', { name: 'Log aktivitas' }).click();

        await page.getByLabel('Aksi').selectOption({ label: 'Login berhasil' });
        await page.getByRole('button', { name: 'Terapkan' }).click();

        const baris = page.getByRole('row').filter({ hasText: 'Login berhasil' }).first();
        await expect(baris).toContainText(USERNAME_ADMIN_E2E);
        await expect(baris).toContainText(/\d{2}-\d{2}-\d{4} \d{2}:\d{2} WIB/);
        await expect(page.getByRole('button', { name: /hapus|ubah/i })).toHaveCount(0);
    });
});
