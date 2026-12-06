import { expect, test } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';
import { bukaRingkasan, cari, daftarkanSantri, nikUji } from './santri-uji';

test.describe('SAN-03 pencarian santri', () => {
    test('menemukan santri dengan NIK, nomor, dan nama', async ({ page }) => {
        await masukSebagaiAdmin(page);
        const nomor = await daftarkanSantri(page, nikUji(401));
        await page.getByRole('link', { name: 'Cari santri' }).click();

        await cari(page, nikUji(401));
        await expect(page.getByRole('row').filter({ hasText: nomor })).toHaveCount(1);
        await cari(page, 'sintetis e2e', '12-03-1999');
        await expect(page.getByRole('row').filter({ hasText: nomor })).toHaveCount(1);
        await expect(page).toHaveURL(/\/santri\/cari$/);

        await bukaRingkasan(page, nomor);
        await expect(page.getByRole('heading', { name: 'Santri Sintetis E2E' })).toBeVisible();
        await expect(page.getByText(nomor)).toBeVisible();
        await expect(page.getByAltText('Foto santri')).toBeVisible();
    });
});
