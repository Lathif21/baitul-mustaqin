import { expect, test } from '@playwright/test';

// Uji asap rangkaian Playwright terhadap server Laravel Rust. Alur AUTH-01 ditulis di tugas login.
test.describe('halaman awal', () => {
    test('menampilkan nama aplikasi dalam bahasa Indonesia', async ({ page }) => {
        await page.goto('/');

        await expect(page.getByRole('heading', { name: 'Baitul Mustaqin' })).toBeVisible();
        await expect(page.locator('html')).toHaveAttribute('lang', 'id');
    });
});
