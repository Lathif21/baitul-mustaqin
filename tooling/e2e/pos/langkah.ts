// Langkah bersama tes e2e pos. Scanner USB mengetik isi QR lalu Enter, jadi isian scan diketik
// dengan cara yang sama; teks dibaca dari seluruh halaman, seperti yang dilihat Admin.
import { $, browser, expect } from '@wdio/globals';

/** Seperti scanner: ketik isi QR lalu Enter, dan tunggu sampai halaman selesai memprosesnya. */
export async function scan(isi: string): Promise<void> {
    const isian = $('#isian-scan');
    await isian.setValue(isi);
    await browser.keys('Enter');
    await browser.waitUntil(async () => (await isian.getAttribute('aria-busy')) === 'false');
}

export async function tungguTeks(teks: string | RegExp): Promise<void> {
    await expect($('body')).toHaveText(
        typeof teks === 'string' ? expect.stringContaining(teks) : expect.stringMatching(teks),
        { wait: 30_000 },
    );
}

/** Scan lalu periksa notifikasinya, misalnya penolakan. */
export async function scanLaluLihat(isi: string, teks: string): Promise<void> {
    await scan(isi);
    await tungguTeks(teks);
}

/** Pilihan `IsianPilihan` (packages/ui): buka tombolnya, ketik di kotak cari, lalu Enter. */
export async function pilih(label: string, nama: string): Promise<void> {
    await $(`//label[normalize-space()="${label}"]/following-sibling::button`).click();
    await $(`input[aria-label="Cari ${label.toLowerCase()}"]`).setValue(nama);
    await browser.keys('Enter');
}

export async function mode(nama: 'Masuk (F1)' | 'Keluar (F2)'): Promise<void> {
    await $(`button*=${nama}`).click();
}

export async function sinkronkan(): Promise<void> {
    await $('button=Sinkronkan').click();
    await tungguTeks('Antrean: 0');
}

/** Scan masuk tanpa titipan ke kamar uji. */
export async function scanMasukTanpaTitipan(nomorSantri: string, kamar: string): Promise<void> {
    await scan(nomorSantri);
    await pilih('Kamar', kamar);
    await $('button=Simpan scan masuk').click();
    await tungguTeks('Scan masuk tercatat');
}
