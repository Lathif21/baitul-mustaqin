import { expect, test, type Browser, type Page } from '@playwright/test';
import { PASSWORD_DPD, buatAkunDpd, masuk, masukSebagaiAdmin } from './bantuan';

function menuUtama(page: Page) {
    return page.getByRole('navigation', { name: 'Menu utama' });
}

/** Admin membuat akun DPD baru, lalu DPD itu masuk di konteks peramban sendiri. */
async function masukSebagaiDpdBaru(page: Page, browser: Browser): Promise<Page> {
    await masukSebagaiAdmin(page);
    await page.getByRole('link', { name: 'Kelola akun' }).click();
    await buatAkunDpd(page, 'dpd-menu-e2e');
    const halamanDpd = await (await browser.newContext()).newPage();
    await masuk(halamanDpd, 'dpd-menu-e2e', PASSWORD_DPD);
    return halamanDpd;
}

test.describe('UI-02 layout berbahasa Indonesia', () => {
    test('Admin melihat menu pusat dan halaman 404 berbahasa Indonesia', async ({ page }) => {
        await masukSebagaiAdmin(page);

        await expect(menuUtama(page).getByRole('link', { name: 'Kelola akun' })).toBeVisible();
        await expect(menuUtama(page).getByRole('link', { name: 'Log aktivitas' })).toBeVisible();

        await page.goto('/tidak-ada');
        await expect(page.getByRole('heading', { name: 'Halaman tidak ditemukan' })).toBeVisible();
        await expect(page.getByText('Kode 404')).toBeVisible();
    });

    test('DPD hanya melihat menu Beranda', async ({ page, browser }) => {
        const halamanDpd = await masukSebagaiDpdBaru(page, browser);

        const menu = menuUtama(halamanDpd);
        await expect(menu.getByRole('link', { name: 'Beranda' })).toBeVisible();
        await expect(menu.getByRole('link', { name: 'Kelola akun' })).toHaveCount(0);
        await expect(menu.getByRole('link', { name: 'Log aktivitas' })).toHaveCount(0);
    });
});
