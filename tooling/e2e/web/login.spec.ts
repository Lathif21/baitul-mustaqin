import { expect, test } from '@playwright/test';

// Uji asap untuk rangkaian Playwright. Alur AUTH-01 lengkap ditulis di tugas login web.
test.describe('halaman login', () => {
    test('menampilkan form login', async ({ page }) => {
        await page.goto('/login');

        await expect(page.getByLabel('Email address')).toBeVisible();
        await expect(page.getByLabel('Password', { exact: true })).toBeVisible();
    });
});
