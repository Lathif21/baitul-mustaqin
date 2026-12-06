// Data santri sintetis untuk e2e: NIK buatan, gambar PNG polos, dan pengisian formulir.
import { expect, type Page } from '@playwright/test';
import { crc32, deflateSync } from 'node:zlib';

/** NIK sintetis laki-laki lahir 12-03-1999 di Donomulyo (350701); `urut` membedakan tiap tes. */
export function nikUji(urut: number): string {
    return `350701120399${String(urut).padStart(4, '0')}`;
}

function potongan(jenis: string, isi: Buffer): Buffer {
    const panjang = Buffer.alloc(4);
    panjang.writeUInt32BE(isi.length);
    const badan = Buffer.concat([Buffer.from(jenis, 'ascii'), isi]);
    const crc = Buffer.alloc(4);
    crc.writeUInt32BE(crc32(badan));
    return Buffer.concat([panjang, badan, crc]);
}

/** PNG RGB polos berwarna abu-abu; cukup untuk crop dan pemeriksaan ukuran di server. */
export function pngPolos(lebar: number, tinggi: number): Buffer {
    const kepala = Buffer.alloc(13);
    kepala.writeUInt32BE(lebar, 0);
    kepala.writeUInt32BE(tinggi, 4);
    kepala.set([8, 2, 0, 0, 0], 8);
    const baris = Buffer.concat([Buffer.from([0]), Buffer.alloc(lebar * 3, 0x99)]);
    const data = deflateSync(Buffer.concat(Array.from({ length: tinggi }, () => baris)));
    const tanda = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
    const ujung = potongan('IEND', Buffer.alloc(0));
    return Buffer.concat([tanda, potongan('IHDR', kepala), potongan('IDAT', data), ujung]);
}

export type Domisili = { kabkota: string; kecamatan: string; desa: string };

export const DONOMULYO: Domisili = {
    kabkota: 'Kabupaten Malang',
    kecamatan: 'Donomulyo',
    desa: 'Tulungrejo',
};

/** Mengisi semua isian wajib kecuali foto, lalu mencentang persetujuan. */
export async function isiDataSantri(page: Page, nik: string, domisili: Domisili): Promise<void> {
    await page.getByLabel('Nama', { exact: true }).fill('Santri Sintetis E2E');
    await page.getByLabel('Laki-laki').check();
    await page.getByLabel('Tempat lahir').fill('Malang');
    await page.getByLabel('Tanggal lahir').fill('12-03-1999');
    await page.getByLabel('NIK').fill(nik);
    await page.getByLabel('Provinsi').selectOption({ label: 'Jawa Timur' });
    await page.getByLabel('Kab/kota').selectOption({ label: domisili.kabkota });
    await page.getByLabel('Kecamatan').selectOption({ label: domisili.kecamatan });
    await page.getByLabel('Desa/kelurahan').selectOption({ label: domisili.desa });
    await page.getByLabel('No. HP').fill('0812-3456-7890');
    await page.getByLabel(/menyetujui data pribadinya/).check();
}

export async function simpanDanLihatNomor(page: Page): Promise<void> {
    await page.getByRole('button', { name: 'Simpan' }).click();
    const pesan = /Santri tersimpan dengan nomor \d{6}3507\d{3}\./;
    await expect(page.getByRole('status')).toHaveText(pesan);
    await expect(page.getByLabel('Nama', { exact: true })).toHaveValue('');
}

const BATAS_PROSES_FOTO_MS = 15_000;

/** Memilih file gambar, lalu memakai hasil crop-nya (dengan perbesaran bila diberikan). */
export async function pilihFotoFile(page: Page, gambar: Buffer, zoom?: string): Promise<void> {
    await page.getByLabel('Pilih file').setInputFiles({
        name: 'foto.png',
        mimeType: 'image/png',
        buffer: gambar,
    });
    await expect(page.getByTestId('bingkai-foto')).toBeVisible();
    if (zoom !== undefined) await page.getByLabel('Perbesar').fill(zoom);
    await page.getByRole('button', { name: 'Pakai foto' }).click();
    await tungguPratinjauFoto(page);
}

/** Crop dan encoding JPEG di peramban bisa melewati 5 detik di runner CI yang sibuk. */
export async function tungguPratinjauFoto(page: Page): Promise<void> {
    const pratinjau = page.getByAltText('Foto santri terpilih');
    await expect(pratinjau).toBeVisible({ timeout: BATAS_PROSES_FOTO_MS });
}

/** Isian multipart untuk pendaftaran langsung lewat HTTP, berdomisili di Kota Malang. */
export function isianHttp(nik: string) {
    return {
        nama: 'Santri Bersamaan E2E',
        jenis_kelamin: 'L',
        tempat_lahir: 'Malang',
        tanggal_lahir: '1999-03-12',
        nik,
        no_hp: '081234567890',
        kode_desa: '3573011001',
        persetujuan: '1',
        foto: { name: 'foto.png', mimeType: 'image/png', buffer: pngPolos(600, 800) },
    };
}

/** Mendaftarkan santri sintetis di Donomulyo lewat formulir; mengembalikan nomor santrinya. */
export async function daftarkanSantri(page: Page, nik: string): Promise<string> {
    await page.goto('/santri/baru');
    await isiDataSantri(page, nik, DONOMULYO);
    await pilihFotoFile(page, pngPolos(600, 800));
    await simpanDanLihatNomor(page);
    const pesan = await page.getByRole('status').textContent();
    return /\d{13}/.exec(pesan ?? '')?.[0] ?? '';
}

/** Mengirim pencarian dan menunggu halaman hasilnya dimuat ulang. */
export async function cari(page: Page, kata: string, tanggalLahir = ''): Promise<void> {
    await page.getByLabel('Nomor santri, NIK, atau nama').fill(kata);
    await page.getByLabel('Tanggal lahir (untuk nama)').fill(tanggalLahir);
    const hasil = page.waitForResponse(
        (jawaban) => jawaban.url().endsWith('/santri/cari') && jawaban.request().method() === 'GET',
    );
    await page.getByRole('button', { name: 'Cari' }).click();
    await hasil;
}

/** Mencari dengan nomor, lalu membuka ringkasan dari satu-satunya hasil. */
export async function bukaRingkasan(page: Page, nomor: string): Promise<void> {
    await page.goto('/santri/cari');
    await cari(page, nomor);
    const tautan = page.getByRole('link', { name: 'Santri Sintetis E2E' });
    await expect(tautan).toHaveCount(1);
    await tautan.click();
}
