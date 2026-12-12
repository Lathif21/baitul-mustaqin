// Loker dan jenis barang dari server (TTP-05, D-77).
export interface Loker {
    id: string;
    kode: string;
    jenisKelamin: 'L' | 'P';
    /** 0 berarti loker kosong. */
    penitipanAktif: number;
}

export interface JenisBarang {
    id: string;
    nama: string;
}
