// KRT-01: alamat di kartu santri (CR80) mengecil bertahap agar muat tanpa terpotong. Ukuran
// dipilih dari jumlah huruf dan jumlah baris, karena tinggi area alamat di kartu tetap.
export type UkuranAlamat = 'normal' | 'kecil' | 'terkecil';

/** Batas muat area alamat template kartu sementara (KRT-02); sesuaikan saat desain final. */
const BATAS = {
    normal: { huruf: 90, baris: 6 },
    kecil: { huruf: 150, baris: 7 },
} as const;

export function ukuranAlamat(baris: readonly string[]): UkuranAlamat {
    const huruf = baris.reduce((jumlah, satu) => jumlah + satu.length, 0);
    const muat = (batas: { huruf: number; baris: number }) =>
        huruf <= batas.huruf && baris.length <= batas.baris;
    if (muat(BATAS.normal)) return 'normal';
    if (muat(BATAS.kecil)) return 'kecil';
    return 'terkecil';
}
