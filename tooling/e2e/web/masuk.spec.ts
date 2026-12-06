import { expect, test, type Page } from '@playwright/test';
import { USERNAME_ADMIN_E2E } from './siapkan-admin';

function passwordAdmin(): string {
    const password = process.env.E2E_PASSWORD_ADMIN;
    if (password === undefined) {
        throw new Error('E2E_PASSWORD_ADMIN belum disiapkan oleh globalSetup.');
    }
    return password;
}

async function masuk(page: Page, password: string): Promise<void> {
    await page.goto('/');
    await page.getByLabel('Username').fill(USERNAME_ADMIN_E2E);
    await page.getByLabel('Password').fill(password);
    await page.getByRole('button', { name: 'Masuk' }).click();
}

test.describe('AUTH-01 login web', () => {
    test('tamu diarahkan ke halaman masuk berbahasa Indonesia', async ({ page }) => {
        await page.goto('/');

        await expect(page).toHaveURL(/\/masuk$/);
        await expect(page.getByRole('heading', { name: 'Baitul Mustaqin' })).toBeVisible();
        await expect(page.locator('html')).toHaveAttribute('lang', 'id');
    });

    test('menampilkan pesan umum untuk password salah', async ({ page }) => {
        await masuk(page, 'password-salah');

        await expect(page.getByText('Username atau password salah.')).toBeVisible();
    });

    test('Admin masuk ke beranda lalu keluar', async ({ page }) => {
        await masuk(page, passwordAdmin());

        await expect(page.getByText('Selamat datang, Admin E2E.')).toBeVisible();
        await page.getByRole('button', { name: 'Keluar' }).click();
        await expect(page).toHaveURL(/\/masuk$/);
    });
});
