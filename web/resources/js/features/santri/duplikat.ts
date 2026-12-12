// Calon duplikat (SAN-07, D-72): bentuk props dan label alasan.
export type AlasanDuplikat = 'nama_tanggal_lahir' | 'nik';

export type SantriPasangan = {
    id: string;
    nomor: string | null;
    nama: string;
    jenisKelamin: 'L' | 'P';
    tanggalLahir: string | null;
    kabkota: string | null;
};

/** Baris daftar: hanya nama dan nomor yang ditampilkan. */
export type BarisDuplikat = {
    id: string;
    alasan: AlasanDuplikat;
    santriA: Pick<SantriPasangan, 'nama' | 'nomor'>;
    santriB: Pick<SantriPasangan, 'nama' | 'nomor'>;
};

export type PasanganDuplikat = {
    id: string;
    alasan: AlasanDuplikat;
    santriA: SantriPasangan;
    santriB: SantriPasangan;
};

export const LABEL_ALASAN_DUPLIKAT: Record<AlasanDuplikat, string> = {
    nama_tanggal_lahir: 'Nama dan tanggal lahir sama',
    nik: 'NIK sama dengan identitas lama',
};
