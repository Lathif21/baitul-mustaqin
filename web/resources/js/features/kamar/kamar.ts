// Kamar dari server (KMR-01, D-77). Kamar nonaktif tetap tampil agar bisa diaktifkan lagi.
export type JenisKelaminKamar = 'L' | 'P';

export interface Kamar {
    id: string;
    nomor: string;
    jenisKelamin: JenisKelaminKamar;
    aktif: boolean;
}

export const labelJenisKamar: Record<JenisKelaminKamar, string> = { L: 'Putra', P: 'Putri' };
