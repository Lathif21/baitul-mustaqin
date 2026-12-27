// Data sintetis di server e2e untuk tes pos, disiapkan lewat web dengan Playwright seperti Admin:
// DPD Kabupaten Malang (izin hanya terbit bila DPD domisili ada), santri dengan izin aktif, kamar
// putra baru, dan token perangkat pos.
import { chromium, expect, type Page } from '@playwright/test';
import { buatAkunDpd, masukSebagaiAdmin } from '../web/bantuan';
import { cariDiTarik, tokenPerangkatBaru } from '../web/pos-uji';
import { bukaProfil, daftarkanSantri, nikUji } from '../web/santri-uji';

export type DataPos = { token: string; nomorSantri: string; kamar: string };

const AKHIRAN = Date.now().toString(36);

async function terbitkanIzin(page: Page, nomorSantri: string): Promise<void> {
    await bukaProfil(page, nomorSantri);
    await page.waitForURL(/\/santri\/[0-9a-f-]{36}$/);
    await page.getByRole('link', { name: 'Terbitkan izin' }).click();
    await page.getByRole('button', { name: 'Terbitkan izin' }).click();
    await expect(page.getByRole('status')).toHaveText('Izin terbit dan berlaku 30 hari.');
}

async function tambahKamarPutra(page: Page, nomor: string): Promise<void> {
    await page.goto('/kamar/baru');
    await page.getByLabel('Nomor kamar').fill(nomor);
    await page.getByLabel('Putra').check();
    await page.getByRole('button', { name: 'Simpan' }).click();
    await expect(page.getByRole('status')).toHaveText('Kamar ditambahkan.');
}

/** Baris baru ditahan tarik data beberapa detik (D-78); ditunggu agar pos langsung menerimanya. */
async function tungguKamarDiTarik(page: Page, token: string, nomor: string): Promise<void> {
    const ada = async () => {
        const kamar = await cariDiTarik({ page, token }, 'kamar', (baris) => baris.nomor === nomor);
        return kamar !== undefined;
    };
    await expect.poll(ada, { timeout: 30_000 }).toBe(true);
}

export async function siapkanDataWeb(alamatWeb: string): Promise<DataPos> {
    const browser = await chromium.launch();
    try {
        const page = await browser.newPage({ baseURL: alamatWeb, locale: 'id-ID' });
        await masukSebagaiAdmin(page);
        await page.goto('/akun');
        await buatAkunDpd(page, `dpd-pos-${AKHIRAN}`);
        const nomorSantri = await daftarkanSantri(page, nikUji(950));
        await terbitkanIzin(page, nomorSantri);
        const kamar = `P-${AKHIRAN}`;
        await tambahKamarPutra(page, kamar);
        const token = await tokenPerangkatBaru(page, `Pos E2E ${AKHIRAN}`);
        await tungguKamarDiTarik(page, token, kamar);
        return { token, nomorSantri, kamar };
    } finally {
        await browser.close();
    }
}
