import { expect, test, type Page } from '@playwright/test';
import { PASSWORD_DPD, buatAkunDpd, masuk, masukSebagaiAdmin } from './bantuan';
import { daftarkanSantri, nikUji } from './santri-uji';

/** Admin mendaftarkan santri di Kab. Malang dan membuat akun DPD-nya, lalu keluar. */
async function siapkanDpdDenganSantri(page: Page): Promise<void> {
    await masukSebagaiAdmin(page);
    await daftarkanSantri(page, nikUji(602));
    await page.getByRole('link', { name: 'Kelola akun' }).click();
    await buatAkunDpd(page, 'dpd-beranda-e2e');
    await page.getByRole('button', { name: 'Keluar' }).click();
}

test.describe('D-68 ringkasan beranda Admin', () => {
    test('Admin melihat santri baru dan membuka daftar yang belum lengkap', async ({ page }) => {
        await masukSebagaiAdmin(page);
        const nomor = await daftarkanSantri(page, nikUji(601));

        await page.getByRole('link', { name: 'Beranda' }).click();
        await expect(page.getByRole('heading', { name: 'Total santri' })).toBeVisible();
        await expect(page.getByRole('heading', { name: 'Sedang di pondok' })).toBeVisible();
        await expect(page.getByRole('heading', { name: 'Izin aktif' })).toBeVisible();
        await expect(page.getByRole('heading', { name: 'Pendaftaran santri baru' })).toBeVisible();
        await expect(page.getByText(nomor)).toBeVisible();
        await expect(page.getByRole('heading', { name: 'Aktivitas terakhir' })).toBeVisible();

        await page.getByRole('link', { name: 'Lihat santri yang datanya belum lengkap' }).click();
        await expect(page).toHaveURL(/\/santri\?belum_lengkap=true$/);
        await expect(page.getByRole('link', { name: 'Data belum lengkap' })).toHaveAttribute(
            'aria-current',
            'true',
        );
    });
});

test.describe('D-68 ringkasan beranda DPD', () => {
    test('DPD melihat ringkasan wilayahnya tanpa aktivitas terakhir', async ({ page }) => {
        await siapkanDpdDenganSantri(page);

        await masuk(page, 'dpd-beranda-e2e', PASSWORD_DPD);
        await expect(page.getByRole('heading', { name: 'Kecamatan terbanyak' })).toBeVisible();
        await expect(page.getByRole('heading', { name: 'Sedang di pondok' })).toBeVisible();
        await expect(page.getByRole('heading', { name: /mencapai 6 minggu/ })).toHaveCount(0);
        await expect(page.getByRole('heading', { name: 'Aktivitas terakhir' })).toHaveCount(0);
    });
});
