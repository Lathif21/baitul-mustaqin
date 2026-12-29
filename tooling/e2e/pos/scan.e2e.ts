// Alur aplikasi pos dari ujung ke ujung (KED-01, KED-02, TTP-01..03, OFF-01, OFF-02): pasang dan
// login, scan masuk dengan titipan dan tanda terima tercetak, setiap penolakan yang bisa terjadi
// di layar scan, scan keluar dengan pengambilan barang, lalu scan offline yang disinkronkan dan
// satu di antaranya ditolak server. Urutannya penting: keadaan pos berlanjut dari tes ke tes.
// Kode yang tidak bisa dicapai dari layar (nik_belum_valid: izin tidak terbit tanpa NIK valid;
// kamar/loker tidak sesuai: pilihan sudah disaring) diuji di Rust dan fixture aturan.
import { readFileSync } from 'node:fs';
import { $, browser, expect } from '@wdio/globals';
import { USERNAME_ADMIN_E2E } from '../web/siapkan-admin';
import { batalkanIzin, terbitkanIzin } from './data-web';
import {
    mode,
    pilih,
    scan,
    scanLaluLihat,
    scanMasukTanpaTitipan,
    sinkronkan,
    tungguTeks,
} from './langkah';
import { lingkungan } from './lingkungan-pos';
import { Proksi } from './proksi';

const PORT_PROKSI = 8012;
const ALASAN = 'Orang tua menjemput lebih awal.';
const JENIS_BARANG = `Ponsel E2E ${Date.now().toString(36)}`;

const alamatWeb = () => lingkungan('E2E_POS_ALAMAT_SERVER');
const nomor = (santri: 'A' | 'B' | 'D' | 'E') => lingkungan(`E2E_POS_NOMOR_${santri}`);
const kamar = () => lingkungan('E2E_POS_KAMAR');
const proksi = new Proksi(PORT_PROKSI, Number(new URL(alamatWeb()).port));

/** Kode tanda terima dan menit (sejak epoch) scan masuk santri A, dipakai saat ia keluar. */
let kodeTandaTerima = '';
let menitMasuk = 0;

async function pasangDanLogin(): Promise<void> {
    await $('#alamat-server').setValue(`http://127.0.0.1:${PORT_PROKSI}`);
    await $('#token-perangkat').setValue(lingkungan('E2E_POS_TOKEN'));
    await $('button=Pasang').click();
    await $('#username').waitForDisplayed({ timeout: 120_000 });
    await $('#username').setValue(USERNAME_ADMIN_E2E);
    await $('#password').setValue(lingkungan('E2E_PASSWORD_ADMIN'));
    await $('button=Masuk').click();
    await tungguTeks('Masuk sebagai');
}

async function masukDenganTitipan(): Promise<void> {
    await scan(nomor('A'));
    await pilih('Kamar', kamar());
    await $('//label[contains(., "Titip barang")]/input').click();
    await $('//label[contains(., "Jenis barang baru")]/input').setValue(JENIS_BARANG);
    await $('button=Tambah jenis').click();
    await pilih('Jenis barang 1', JENIS_BARANG);
    await $('button=Simpan scan masuk').click();
    await tungguTeks(/Tanda terima TT-[2-9A-Z]{8} dicetak\./);
    kodeTandaTerima = /TT-[2-9A-Z]{8}/.exec(await $('body').getText())?.[0] ?? '';
    menitMasuk = Math.floor(Date.now() / 60_000);
    expect(readFileSync(lingkungan('PRINTER_TANDA_TERIMA'), 'latin1')).toContain(kodeTandaTerima);
    await sinkronkan();
}

async function penolakanScanMasuk(): Promise<void> {
    await scanLaluLihat(nomor('A'), 'Santri masih di pondok.');
    await scanLaluLihat(nomor('B'), 'Santri belum punya izin aktif dari DPD.');
    await scanLaluLihat('2699999999999', 'Data santri belum tersinkron');
    await scanLaluLihat('bukan-isi-qr-pondok', 'QR tidak dikenal');
}

async function penolakanScanKeluar(): Promise<void> {
    await mode('Keluar (F2)');
    await scanLaluLihat('TT-ABCD2345', 'Scan kartu santri dulu');
    await scanLaluLihat(nomor('B'), 'Santri tidak sedang di pondok.');
    await scan(nomor('A'));
    await expect($('button=Simpan scan keluar')).toBeDisabled();
    await scanLaluLihat('TT-ZZZZ2345', 'bukan milik santri tersebut');
}

/** Waktu masuk dan keluar dibulatkan ke menit, dan keluar harus setelah masuk (D-79). */
async function tungguMenitBerikutnya(): Promise<void> {
    const sisa = (menitMasuk + 1) * 60_000 - Date.now();
    if (sisa > 0) await browser.pause(sisa + 1_000);
}

async function keluarDenganTandaTerima(): Promise<void> {
    await tungguMenitBerikutnya();
    await scanLaluLihat(kodeTandaTerima, 'Barang cocok');
    await $('button=Simpan scan keluar').click();
    await tungguTeks('Keluar sebelum seminggu: isi alasannya.');
    await $('#alasan-keluar').setValue(ALASAN);
    await $('button=Simpan scan keluar').click();
    await tungguTeks('Scan keluar tercatat');
    await sinkronkan();
}

/** Izin baru ditarik pos saat santri discan (OFF-03); scan diulang sampai izinnya sampai. */
async function jedaSetelahKeluar(): Promise<void> {
    await terbitkanIzin(alamatWeb(), nomor('A'));
    await mode('Masuk (F1)');
    const isJeda = async () => {
        await scan(nomor('A'));
        return (await $('body').getText()).includes('Jeda belum terpenuhi.');
    };
    await browser.waitUntil(isJeda, { timeout: 60_000, interval: 3_000 });
}

/** Izin D dibatalkan di web saat pos offline, jadi pos menerima scan-nya tetapi server menolak. */
async function offlineLaluSinkron(): Promise<void> {
    await proksi.putus();
    await batalkanIzin(alamatWeb(), nomor('D'));
    await $('button=Sinkronkan').click();
    await tungguTeks('Offline');
    await scanMasukTanpaTitipan(nomor('D'), kamar());
    await scanMasukTanpaTitipan(nomor('E'), kamar());
    await tungguTeks('Antrean: 2');
    await proksi.sambung();
    await sinkronkan();
    await tungguTeks('Perlu ditinjau (1)');
}

async function tinjauPenolakanServer(): Promise<void> {
    await $('button*=Perlu ditinjau (1)').click();
    await tungguTeks('alasan: ');
    await $('button=Sudah ditinjau di web').click();
    await tungguTeks('Tidak ada aksi yang perlu ditinjau.');
    await tungguTeks('Perlu ditinjau (0)');
}

describe('KED-01, KED-02, TTP-01..03, OFF-01, OFF-02 aplikasi pos', () => {
    before(() => proksi.sambung());
    after(() => proksi.putus());

    it('memasang perangkat dan login Admin', pasangDanLogin);
    it('mencatat scan masuk dengan titipan dan tanda terima tercetak', masukDenganTitipan);
    it('menolak scan masuk santri di pondok, tanpa izin, dan QR asing', penolakanScanMasuk);
    it('menolak scan keluar tanpa kedatangan atau dengan bukti salah', penolakanScanKeluar);
    it('mencatat scan keluar dengan tanda terima dan alasan', keluarDenganTandaTerima);
    it('menolak scan masuk sebelum jeda terpenuhi', jedaSetelahKeluar);
    it('mencatat scan offline lalu sinkron dengan satu penolakan server', offlineLaluSinkron);
    it('menandai aksi yang ditolak server sebagai sudah ditinjau', tinjauPenolakanServer);
});
