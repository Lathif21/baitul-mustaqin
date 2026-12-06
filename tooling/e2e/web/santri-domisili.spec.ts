import { expect, test, type Page } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';
import { bukaRingkasan, daftarkanSantri, nikUji } from './santri-uji';

/** Admin mendaftarkan santri sintetis baru, lalu membuka ringkasannya. */
async function bukaSantriBaru(page: Page, urutNik: number): Promise<void> {
    await masukSebagaiAdmin(page);
    await bukaRingkasan(page, await daftarkanSantri(page, nikUji(urutNik)));
}

/** Desa pertama dari kecamatan pertama di Kota Malang, di luar domisili pendaftaran. */
async function pilihDesaDiKotaMalang(page: Page): Promise<void> {
    await page.getByLabel('Provinsi').selectOption({ label: 'Jawa Timur' });
    await page.getByLabel('Kab/kota').selectOption({ label: 'Kota Malang' });
    await page.getByLabel('Kecamatan').selectOption({ index: 1 });
    await page.getByLabel('Desa/kelurahan').selectOption({ index: 1 });
}

// Pindah yang berhasil memerlukan domisili yang berlaku sebelum hari ini; itu dicakup tes
// database dengan waktu tetap. Di sini: koreksi alamat, dan pindah pada hari pendaftaran ditolak.
test.describe('SAN-04 domisili santri', () => {
    test('mengoreksi alamat tanpa riwayat baru', async ({ page }) => {
        await bukaSantriBaru(page, 402);

        await page.getByRole('link', { name: 'Koreksi alamat' }).click();
        await page.getByLabel('RT', { exact: true }).fill('7');
        await page.getByRole('button', { name: 'Simpan koreksi' }).click();

        await expect(page.getByRole('status')).toHaveText('Alamat dikoreksi.');
        const riwayat = page.getByRole('table').getByRole('row');
        await expect(riwayat).toHaveCount(2);
        await expect(riwayat.filter({ hasText: 'RT 7/RW -' })).toContainText('sekarang');
    });

    test('menolak pindah pada hari domisili pertama berlaku', async ({ page }) => {
        await bukaSantriBaru(page, 403);

        await page.getByRole('link', { name: 'Pindah domisili' }).click();
        await pilihDesaDiKotaMalang(page);
        await page.getByRole('button', { name: 'Simpan pindah domisili' }).click();

        const pesan = 'Tanggal pindah harus setelah domisili lama mulai berlaku.';
        await expect(page.getByText(pesan)).toBeVisible();
    });
});
