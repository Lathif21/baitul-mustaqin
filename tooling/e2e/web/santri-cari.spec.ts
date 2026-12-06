import { expect, test, type Page } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';
import {
    DONOMULYO,
    isiDataSantri,
    nikUji,
    pilihFotoFile,
    pngPolos,
    simpanDanLihatNomor,
} from './santri-uji';

async function daftarkanSantri(page: Page, nik: string): Promise<string> {
    await page.goto('/santri/baru');
    await isiDataSantri(page, nik, DONOMULYO);
    await pilihFotoFile(page, pngPolos(600, 800));
    await simpanDanLihatNomor(page);
    const pesan = await page.getByRole('status').textContent();
    return /\d{13}/.exec(pesan ?? '')?.[0] ?? '';
}

async function cari(page: Page, kata: string, tanggalLahir = ''): Promise<void> {
    await page.getByLabel('Nomor santri, NIK, atau nama').fill(kata);
    await page.getByLabel('Tanggal lahir (untuk nama)').fill(tanggalLahir);
    const hasil = page.waitForResponse(
        (jawaban) => jawaban.url().endsWith('/santri/cari') && jawaban.request().method() === 'GET',
    );
    await page.getByRole('button', { name: 'Cari' }).click();
    await hasil;
}

/** Mencari dengan nomor, lalu membuka ringkasan dari satu-satunya hasil. */
async function bukaRingkasan(page: Page, nomor: string): Promise<void> {
    await cari(page, nomor);
    const tautan = page.getByRole('link', { name: 'Santri Sintetis E2E' });
    await expect(tautan).toHaveCount(1);
    await tautan.click();
}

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
