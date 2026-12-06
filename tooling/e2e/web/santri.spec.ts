import { expect, test, type Browser } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';
import {
    DONOMULYO,
    isianHttp,
    isiDataSantri,
    nikUji,
    pilihFotoFile,
    pngPolos,
    simpanDanLihatNomor,
} from './santri-uji';

test.describe('SAN-01 pendaftaran santri', () => {
    test('Admin mendaftarkan santri dengan foto dari file yang di-crop 3:4', async ({ page }) => {
        await masukSebagaiAdmin(page);
        await page.getByRole('link', { name: 'Daftarkan santri' }).click();
        await isiDataSantri(page, nikUji(101), DONOMULYO);

        await pilihFotoFile(page, pngPolos(1600, 1200), '1.5');

        await simpanDanLihatNomor(page);
    });

    test('menandai persetujuan dan NIK yang tidak cocok', async ({ page }) => {
        await masukSebagaiAdmin(page);
        await page.goto('/santri/baru');
        await isiDataSantri(page, nikUji(102).replace('120399', '130399'), DONOMULYO);
        await page.getByLabel(/menyetujui data pribadinya/).uncheck();
        await pilihFotoFile(page, pngPolos(600, 800));

        await page.getByRole('button', { name: 'Simpan' }).click();

        await expect(page.getByText('Persetujuan santri wajib dicatat.')).toBeVisible();
        await expect(page.getByText(/Tanggal lahir di NIK tidak sama/)).toBeVisible();
    });
});

/** Satu sesi Admin per pendaftaran, agar pesan kilat tiap pendaftaran tidak saling menimpa. */
async function daftarkanLewatHttp(browser: Browser, urut: number): Promise<string> {
    const konteks = await browser.newContext();
    await masukSebagaiAdmin(await konteks.newPage());
    const token = (await konteks.cookies()).find((kue) => kue.name === 'XSRF-TOKEN')?.value ?? '';
    const jawaban = await konteks.request.post('/santri', {
        headers: { 'X-XSRF-TOKEN': decodeURIComponent(token) },
        multipart: isianHttp(nikUji(300 + urut)),
    });
    const nomor = /Santri tersimpan dengan nomor (\d{13})/.exec(await jawaban.text())?.[1];
    await konteks.close();
    return nomor ?? `gagal: ${jawaban.status()}`;
}

test.describe('SAN-02 nomor santri', () => {
    test('pendaftaran bersamaan mendapat nomor berurutan tanpa celah', async ({ browser }) => {
        const daftarkan = (urut: number) => daftarkanLewatHttp(browser, urut);
        const nomor = await Promise.all([1, 2, 3, 4, 5].map(daftarkan));

        expect(nomor.every((satu) => /^\d{6}3573\d{3}$/.test(satu))).toBe(true);
        const urutan = nomor.map((satu) => Number(satu.slice(10))).sort((a, b) => a - b);
        expect(urutan).toEqual([1, 2, 3, 4, 5]);
    });
});
