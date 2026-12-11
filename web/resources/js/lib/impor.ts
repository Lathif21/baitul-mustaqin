// Label halaman impor data lama (IMP-01). Kode berasal dari domain impor di server.

export interface BatchImpor {
    id: string;
    namaFile: string;
    status: 'diproses' | 'perlu_tinjau' | 'selesai' | 'gagal';
    sedangDibaca: boolean;
    dibuat: string;
    jumlahBaris: number | null;
    barisDibaca: number;
    terbaca: number;
    gagal: number;
    alasanGagal: string | null;
}

export const labelStatusBatch: Record<BatchImpor['status'], string> = {
    diproses: 'Diproses',
    perlu_tinjau: 'Perlu ditinjau',
    selesai: 'Selesai',
    gagal: 'Gagal',
};

const pesanAlasan: Record<string, string> = {
    baris_tanpa_nama: 'Kolom nama kosong.',
    isian_ganda_tanggal_masuk: 'Ada lebih dari satu tanggal masuk.',
    isian_ganda_jumlah_kedatangan: 'Ada lebih dari satu jumlah kedatangan.',
    isian_ganda_jenis_identitas: 'Ada lebih dari satu jenis identitas.',
    isian_ganda_nomor_identitas: 'Ada lebih dari satu nomor identitas.',
    file_tidak_terbaca: 'File tidak bisa dibaca sebagai lembar kerja Excel.',
    file_tanpa_lembar: 'File tidak berisi lembar kerja.',
};

export function pesanAlasanImpor(kode: string): string {
    return pesanAlasan[kode] ?? kode;
}
