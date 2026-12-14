// Aksi pos yang ditolak (OFF-02, D-83), seperti dikirim `aksi_pos::props_aksi`. Isi mentah aksi
// tidak dikirim; `alasan` sudah berupa pesan Indonesia dari server.

export type StatusTinjauan = 'ditolak' | 'ditinjau';

export type SantriAksi = { id: string; nomor: string | null; nama: string };

export type Tinjauan = { oleh: string | null; waktu: string; catatan: string };

export type AksiPos = {
    id: string;
    jenis: string;
    terjadiAt: string;
    perangkat: string;
    adminPos: string | null;
    alasan: string;
    santri: SantriAksi | null;
    tinjauan: Tinjauan | null;
};

const LABEL_JENIS_AKSI: Record<string, string> = {
    scan_masuk: 'Scan masuk',
    scan_keluar: 'Scan keluar',
    jenis_barang_baru: 'Jenis barang baru',
};

// Jenis yang tidak dikenal server ditampilkan apa adanya.
export function labelJenisAksi(jenis: string): string {
    return LABEL_JENIS_AKSI[jenis] ?? jenis;
}
