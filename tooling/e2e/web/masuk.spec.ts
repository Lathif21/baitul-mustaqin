import { expect, test } from '@playwright/test';
import { masuk, masukSebagaiAdmin } from './bantuan';
import { USERNAME_ADMIN_E2E } from './siapkan-admin';

test.describe('AUTH-01 login web', () => {
    test('tamu diarahkan ke halaman masuk berbahasa Indonesia', async ({ page }) => {
        await page.goto('/');

        await expect(page).toHaveURL(/\/masuk$/);
        await expect(page.getByRole('heading', { name: 'Baitul Mustaqin' })).toBeVisible();
        await expect(page.locator('html')).toHaveAttribute('lang', 'id');
    });

    test('menampilkan pesan umum untuk password salah', async ({ page }) => {
        await masuk(page, USERNAME_ADMIN_E2E, 'password-salah');

        await expect(page.getByText('Username atau password salah.')).toBeVisible();
    });

    test('Admin masuk ke beranda lalu keluar', async ({ page }) => {
        await masukSebagaiAdmin(page);

        await expect(
            page.getByRole('heading', { name: "Assalamu'alaikum, Admin E2E" }),
        ).toBeVisible();
        await page.getByRole('button', { name: 'Keluar' }).click();
        await expect(page).toHaveURL(/\/masuk$/);
    });
});
