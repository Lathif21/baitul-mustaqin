// Periode laporan (D-33, D-88): satu minggu Senin–Minggu atau satu bulan, dalam WIB. Server yang
// menghitung rentangnya; di sini hanya menyusun query string.
export type JenisPeriode = 'mingguan' | 'bulanan';

export interface IsianPeriode {
    jenis: JenisPeriode;
    /** "YYYY-MM-DD", tanggal mana saja di minggu itu. */
    tanggal: string;
    /** 1–12. */
    bulan: number;
    tahun: number;
}

export const namaBulan = [
    'Januari',
    'Februari',
    'Maret',
    'April',
    'Mei',
    'Juni',
    'Juli',
    'Agustus',
    'September',
    'Oktober',
    'November',
    'Desember',
];

export function queryPeriode(periode: IsianPeriode): Record<string, string> {
    if (periode.jenis === 'mingguan') return { periode: 'mingguan', tanggal: periode.tanggal };
    const bulan = String(periode.bulan).padStart(2, '0');
    return { periode: 'bulanan', bulan: `${periode.tahun}-${bulan}` };
}

export function tautan(alamat: string, query: Record<string, string>): string {
    const isi = new URLSearchParams(query).toString();
    return isi === '' ? alamat : `${alamat}?${isi}`;
}
