// Isi kartu santri dari server (KRT-01, D-23). `qr` berupa data URI SVG berisi nomor santri,
// kosong bila santri belum punya nomor.
export type IsiKartu = {
    santriId: string;
    nomor: string | null;
    nama: string;
    jenisKelamin: 'L' | 'P';
    tempatLahir: string | null;
    tanggalLahir: string | null;
    pekerjaan: string | null;
    alamat: string[];
    adaFoto: boolean;
    qr: string | null;
};
