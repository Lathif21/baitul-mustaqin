// Data sintetis di server e2e untuk tes pos, disiapkan lewat web dengan Playwright seperti Admin:
// DPD Kabupaten Malang (izin hanya terbit bila DPD domisili ada), empat santri, kamar putra baru,
// dan token perangkat pos. Tes pos juga memakai web untuk mengubah izin di tengah alur.
import { chromium, expect, type Page } from '@playwright/test';
import { buatAkunDpd, masukSebagaiAdmin } from '../web/bantuan';
import { cariDiTarik, tokenPerangkatBaru } from '../web/pos-uji';
import { bukaProfil, daftarkanSantri, nikUji } from '../web/santri-uji';

/**
 * Santri uji: `a` alur utama, `b` tanpa izin, `d` izinnya dibatalkan di web saat pos offline,
 * `e` scan masuk offline yang diterima.
 */
export type NomorSantri = { a: string; b: string; d: string; e: string };

export type DataPos = { token: string; kamar: string; nomor: NomorSantri };

const AKHIRAN = Date.now().toString(36);

async function bukaProfilSantri(page: Page, nomorSantri: string): Promise<void> {
    await bukaProfil(page, nomorSantri);
    await page.waitForURL(/\/santri\/[0-9a-f-]{36}$/);
}

async function terbitkanIzinDi(page: Page, nomorSantri: string): Promise<void> {
    await bukaProfilSantri(page, nomorSantri);
    await page.getByRole('link', { name: 'Terbitkan izin' }).click();
    await page.getByRole('button', { name: 'Terbitkan izin' }).click();
    await expect(page.getByRole('status')).toHaveText('Izin terbit dan berlaku 30 hari.');
}

async function batalkanIzinDi(page: Page, nomorSantri: string): Promise<void> {
    await bukaProfilSantri(page, nomorSantri);
    await page.getByRole('button', { name: 'Batalkan izin' }).click();
    await expect(page.getByRole('link', { name: 'Terbitkan izin' })).toBeVisible();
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

/** Admin e2e yang sudah masuk di web menjalankan `langkah`, lalu browsernya ditutup. */
export async function sebagaiAdmin<T>(alamatWeb: string, langkah: (page: Page) => Promise<T>) {
    const browser = await chromium.launch();
    try {
        const page = await browser.newPage({ baseURL: alamatWeb, locale: 'id-ID' });
        await masukSebagaiAdmin(page);
        return await langkah(page);
    } finally {
        await browser.close();
    }
}

export function terbitkanIzin(alamatWeb: string, nomorSantri: string): Promise<void> {
    return sebagaiAdmin(alamatWeb, (page) => terbitkanIzinDi(page, nomorSantri));
}

export function batalkanIzin(alamatWeb: string, nomorSantri: string): Promise<void> {
    return sebagaiAdmin(alamatWeb, (page) => batalkanIzinDi(page, nomorSantri));
}

async function santriBerizin(page: Page, urut: number): Promise<string> {
    const nomor = await daftarkanSantri(page, nikUji(urut));
    await terbitkanIzinDi(page, nomor);
    return nomor;
}

async function siapkanSemua(page: Page): Promise<DataPos> {
    await page.goto('/akun');
    await buatAkunDpd(page, `dpd-pos-${AKHIRAN}`);
    const nomor = {
        a: await santriBerizin(page, 950),
        b: await daftarkanSantri(page, nikUji(951)),
        d: await santriBerizin(page, 952),
        e: await santriBerizin(page, 953),
    };
    const kamar = `P-${AKHIRAN}`;
    await tambahKamarPutra(page, kamar);
    const token = await tokenPerangkatBaru(page, `Pos E2E ${AKHIRAN}`);
    await tungguKamarDiTarik(page, token, kamar);
    return { token, kamar, nomor };
}

export function siapkanDataWeb(alamatWeb: string): Promise<DataPos> {
    return sebagaiAdmin(alamatWeb, siapkanSemua);
}
