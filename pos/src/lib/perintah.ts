// Satu fungsi bertipe per perintah Tauri (vue.md); komponen tidak memanggil `invoke` langsung.
import { invoke } from '@tauri-apps/api/core';

/** Galat dari perintah Rust: `kode` stabil, `pesan` siap tampil. */
export type PesanGalat = { kode: string; pesan: string };

export type StatusAplikasi = { versi: string; versi_skema: number };

export type RingkasanSantri = {
    id: string;
    nomor_santri: string | null;
    nama: string;
    jenis_kelamin: 'L' | 'P';
    tanggal_lahir: string | null;
};

export type HasilCari = { santri: RingkasanSantri[]; ada_lainnya: boolean };

export type HasilScan =
    | { jenis: 'kartu_santri'; santri: RingkasanSantri }
    | { jenis: 'data_belum_tersinkron' }
    | { jenis: 'tanda_terima'; kode: string }
    | { jenis: 'tidak_dikenal' };

export function statusAplikasi(): Promise<StatusAplikasi> {
    return invoke<StatusAplikasi>('status_aplikasi');
}

export function pindai(isi: string): Promise<HasilScan> {
    return invoke<HasilScan>('pindai', { isi });
}

/** Tanggal lahir `YYYY-MM-DD`, atau kosong untuk pencarian nomor santri. */
export function cariSantri(kata: string, tanggalLahir: string): Promise<HasilCari> {
    return invoke<HasilCari>('cari_santri', { kata, tanggalLahir: tanggalLahir || null });
}

export function isPesanGalat(nilai: unknown): nilai is PesanGalat {
    return typeof nilai === 'object' && nilai !== null && 'kode' in nilai && 'pesan' in nilai;
}

/** Pesan galat untuk layar, dengan cadangan bila galat bukan dari perintah Rust. */
export function pesanDari(galat: unknown, cadangan: string): string {
    return isPesanGalat(galat) ? galat.pesan : cadangan;
}
