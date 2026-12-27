// Satu fungsi bertipe per perintah Tauri (vue.md); komponen tidak memanggil `invoke` langsung.
import { invoke } from '@tauri-apps/api/core';

/** Galat dari perintah Rust: `kode` stabil, `pesan` siap tampil. */
export type PesanGalat = { kode: string; pesan: string };

export type StatusAplikasi = { versi: string; versi_skema: number };

export type IsiScan =
    | { jenis: 'kartu_santri'; nomor_santri: string }
    | { jenis: 'tanda_terima'; kode: string }
    | { jenis: 'tidak_dikenal' };

export function statusAplikasi(): Promise<StatusAplikasi> {
    return invoke<StatusAplikasi>('status_aplikasi');
}

export function bedakanIsiScan(isi: string): Promise<IsiScan> {
    return invoke<IsiScan>('bedakan_isi_scan', { isi });
}

export function isPesanGalat(nilai: unknown): nilai is PesanGalat {
    return typeof nilai === 'object' && nilai !== null && 'kode' in nilai && 'pesan' in nilai;
}
