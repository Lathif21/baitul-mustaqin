// Alur utama aplikasi pos (KED-01, KED-02, TTP-01..03, OFF-02): pasang perangkat, login Admin,
// scan masuk dengan titipan dan tanda terima tercetak, sinkron, lalu scan keluar dengan tanda
// terima, sinkron lagi tanpa aksi yang ditolak server. Scanner USB mengetik isi QR lalu Enter, jadi
// di sini isian scan diketik dengan cara yang sama.
import { readFileSync } from 'node:fs';
import { $, browser, expect } from '@wdio/globals';
import { USERNAME_ADMIN_E2E } from '../web/siapkan-admin';
import { lingkungan } from './lingkungan-pos';

/** Kode tanda terima dari tes scan masuk, dipakai tes scan keluar sesudahnya. */
let kodeTandaTerima = '';
const ALASAN = 'Orang tua menjemput lebih awal.';
/** Menit (sejak epoch) saat scan masuk tercatat. */
let menitMasuk = 0;

const JENIS_BARANG = `Ponsel E2E ${Date.now().toString(36)}`;

/** Seperti scanner: ketik isi QR lalu Enter, dan tunggu sampai halaman selesai memprosesnya. */
async function scan(isi: string): Promise<void> {
    const isian = $('#isian-scan');
    await isian.setValue(isi);
    await browser.keys('Enter');
    await browser.waitUntil(async () => (await isian.getAttribute('aria-busy')) === 'false');
}

async function tungguTeks(teks: string | RegExp): Promise<void> {
    await expect($('body')).toHaveText(
        typeof teks === 'string' ? expect.stringContaining(teks) : expect.stringMatching(teks),
        { wait: 30_000 },
    );
}

/** Pilihan `IsianPilihan` (packages/ui): buka tombolnya, ketik di kotak cari, lalu Enter. */
async function pilih(label: string, nama: string): Promise<void> {
    await $(`//label[normalize-space()="${label}"]/following-sibling::button`).click();
    await $(`input[aria-label="Cari ${label.toLowerCase()}"]`).setValue(nama);
    await browser.keys('Enter');
}

async function sinkronkan(): Promise<void> {
    await $('button=Sinkronkan').click();
    await tungguTeks('Antrean: 0');
}

async function scanMasukDenganTitipan(nomorSantri: string, kamar: string): Promise<string> {
    await scan(nomorSantri);
    await pilih('Kamar', kamar);
    await $('//label[contains(., "Titip barang")]/input').click();
    await $('//label[contains(., "Jenis barang baru")]/input').setValue(JENIS_BARANG);
    await $('button=Tambah jenis').click();
    await pilih('Jenis barang 1', JENIS_BARANG);
    await $('button=Simpan scan masuk').click();
    await tungguTeks(/Tanda terima TT-[2-9A-Z]{8} dicetak\./);
    return /TT-[2-9A-Z]{8}/.exec(await $('body').getText())?.[0] ?? '';
}

async function pasangDanLogin(): Promise<void> {
    await $('#alamat-server').setValue(lingkungan('E2E_POS_ALAMAT_SERVER'));
    await $('#token-perangkat').setValue(lingkungan('E2E_POS_TOKEN'));
    await $('button=Pasang').click();
    await $('#username').waitForDisplayed({ timeout: 120_000 });
    await $('#username').setValue(USERNAME_ADMIN_E2E);
    await $('#password').setValue(lingkungan('E2E_PASSWORD_ADMIN'));
    await $('button=Masuk').click();
    await tungguTeks('Masuk sebagai');
}

async function masukLaluSinkron(): Promise<void> {
    const kode = await scanMasukDenganTitipan(
        lingkungan('E2E_POS_NOMOR_SANTRI'),
        lingkungan('E2E_POS_KAMAR'),
    );
    expect(readFileSync(lingkungan('PRINTER_TANDA_TERIMA'), 'latin1')).toContain(kode);
    await sinkronkan();
    kodeTandaTerima = kode;
    menitMasuk = Math.floor(Date.now() / 60_000);
}

/** Waktu masuk dan keluar dibulatkan ke menit, dan keluar harus setelah masuk (D-79). */
async function tungguMenitBerikutnya(): Promise<void> {
    const sisa = (menitMasuk + 1) * 60_000 - Date.now();
    if (sisa > 0) await browser.pause(sisa + 1_000);
}

async function keluarLaluSinkron(): Promise<void> {
    await tungguMenitBerikutnya();
    await $('button*=Keluar (F2)').click();
    await scan(lingkungan('E2E_POS_NOMOR_SANTRI'));
    await $('#alasan-keluar').setValue(ALASAN);
    await expect($('#alasan-keluar')).toHaveValue(ALASAN);
    await scan(kodeTandaTerima);
    await expect($('#alasan-keluar')).toHaveValue(ALASAN);
    await tungguTeks('Barang cocok');
    await $('button=Simpan scan keluar').click();
    await tungguTeks('Scan keluar tercatat');
    await sinkronkan();
    await tungguTeks('Perlu ditinjau (0)');
}

describe('KED-01, KED-02, TTP-03 scan masuk dan keluar di pos', () => {
    it('memasang perangkat dan login Admin', pasangDanLogin);
    it('mencatat scan masuk dengan titipan, mencetak tanda terima, lalu sinkron', masukLaluSinkron);
    it('mencatat scan keluar sebelum seminggu dengan alasan dan tanda terima', keluarLaluSinkron);
});
