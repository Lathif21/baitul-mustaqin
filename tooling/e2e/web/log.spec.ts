import { expect, test } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';
import { USERNAME_ADMIN_E2E } from './siapkan-admin';

test.describe('LOG-04 halaman log aktivitas', () => {
    test('Admin melihat login-nya di log dengan waktu WIB', async ({ page }) => {
        await masukSebagaiAdmin(page);
        await page.getByRole('link', { name: 'Log aktivitas' }).click();

        await page.getByLabel('Aksi').selectOption({ label: 'Login berhasil' });
        await page.getByRole('button', { name: 'Terapkan' }).click();

        // Tes lain masuk secara paralel; baris teratas belum tentu milik Admin.
        const login = page.getByRole('row').filter({ hasText: 'Login berhasil' });
        const baris = login.filter({ hasText: USERNAME_ADMIN_E2E }).first();
        await expect(baris).toBeVisible();
        await expect(baris).toContainText(/\d{2}-\d{2}-\d{4} \d{2}:\d{2} WIB/);
        await expect(page.getByRole('button', { name: /hapus|ubah/i })).toHaveCount(0);
    });
});

test.describe('UI-02 isian tanggal DD-MM-YYYY', () => {
    test('menyaring dengan tanggal DD-MM-YYYY dan menolak format lain', async ({ page }) => {
        await masukSebagaiAdmin(page);
        await page.goto('/log');

        await page.getByLabel('Dari tanggal').fill('2026-12-06');
        await page.getByLabel('Dari tanggal').blur();
        await expect(page.getByText('Tanggal harus DD-MM-YYYY')).toBeVisible();

        await page.getByLabel('Dari tanggal').fill('01-01-2020');
        const permintaan = page.waitForRequest(/\/log\?.*dari=2020-01-01/);
        await page.getByRole('button', { name: 'Terapkan' }).click();
        await permintaan;
        await expect(page.getByLabel('Dari tanggal')).toHaveValue('01-01-2020');
    });
});
