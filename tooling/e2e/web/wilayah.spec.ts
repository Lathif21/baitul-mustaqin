import { expect, test, type Page } from '@playwright/test';
import { masukSebagaiAdmin, pilihDariDaftar } from './bantuan';

async function bukaFormulirSantriBaru(page: Page): Promise<void> {
    await masukSebagaiAdmin(page);
    await page.goto('/santri/baru');
}

test.describe('WIL-02 dropdown wilayah berkotak cari', () => {
    test('mencari kab/kota lalu memakainya dengan keyboard', async ({ page }) => {
        await bukaFormulirSantriBaru(page);
        await pilihDariDaftar(page, 'Provinsi', 'Jawa Timur');

        await page.getByLabel('Kab/kota', { exact: true }).click();
        const kotakCari = page.getByRole('combobox', { name: 'Cari kab/kota' });
        await kotakCari.fill('sura');
        await expect(page.getByRole('option')).toHaveText(['Kota Surabaya']);
        await kotakCari.press('Enter');

        await expect(page.getByLabel('Kab/kota', { exact: true })).toHaveText('Kota Surabaya');
        await page.getByLabel('Kecamatan', { exact: true }).click();
        await expect(page.getByRole('option').first()).toBeVisible();
    });

    test('memberi tahu bila tidak ada yang cocok', async ({ page }) => {
        await bukaFormulirSantriBaru(page);
        await page.getByLabel('Provinsi', { exact: true }).click();
        await page.getByRole('combobox', { name: 'Cari provinsi' }).fill('tidak ada');

        await expect(page.getByText('Tidak ada yang cocok.')).toBeVisible();
    });
});
