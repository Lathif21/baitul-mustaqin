// Label halaman impor data lama (IMP-01). Kode berasal dari domain impor di server.

export interface BatchImpor {
    id: string;
    namaFile: string;
    status: 'diproses' | 'perlu_tinjau' | 'selesai' | 'gagal';
    sedangDibaca: boolean;
    sedangDisimpan: boolean;
    dibuat: string;
    jumlahBaris: number | null;
    barisDibaca: number;
    terbaca: number;
    baru: number;
    perluCek: number;
    diperbarui: number;
    gagal: number;
    tanggalLahirPerluDilengkapi: number;
    kabkotaBelumCocok: number;
    alasanGagal: string | null;
}

/** Keputusan pencocokan teks kab/kota data lama (IMP-03). */
export interface PencocokanKabkota {
    id: string;
    teks: string;
    kabkota: { kode: string; nama: string } | null;
    otomatis: boolean;
    jumlahBaris: number;
}

export interface KabkotaPilihan {
    kode: string;
    nama: string;
    namaProvinsi: string;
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
    jenis_kelamin_tidak_dikenal: 'Jenis kelamin tidak dikenal dan tidak bisa dibaca dari NIK.',
    kabkota_kosong: 'Kolom kab/kota kosong.',
    data_pribadi_dihapus: 'Data pribadi santri ini sudah dihapus atas permintaan.',
    tanpa_nomor_santri: 'Tanpa nomor santri: tanggal masuk kosong.',
    kedatangan_di_atas_batas: 'Jumlah kedatangan melebihi batas wajar.',
    nik_perlu_dilengkapi: 'NIK perlu dilengkapi.',
    file_tidak_terbaca: 'File tidak bisa dibaca sebagai lembar kerja Excel.',
    file_tanpa_lembar: 'File tidak berisi lembar kerja.',
};

export function pesanAlasanImpor(kode: string): string {
    return pesanAlasan[kode] ?? kode;
}
