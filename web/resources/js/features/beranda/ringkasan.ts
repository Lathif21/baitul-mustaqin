// Bentuk props ringkasan beranda dari server (D-68) dan format tampilannya.

export type JumlahWilayah = { nama: string; jumlah: number };

export type SantriBaru = {
    id: string;
    nomor: string | null;
    nama: string;
    kabkota: string | null;
    /** UTC (ISO 8601); ditampilkan dalam WIB. */
    waktu: string;
};

export type RingkasanBeranda = {
    total: number;
    putra: number;
    putri: number;
    belumLengkap: number;
    bulanIni: number;
    bulanLalu: number;
    grafik: { tahun: number; pilihanTahun: number[]; perBulan: number[] };
    sebaran: { tingkat: 'kabkota' | 'kecamatan'; wilayah: JumlahWilayah[] };
    santriBaru: SantriBaru[];
};

/** Santri di pondok dan izin aktif dalam cakupan pengguna (D-68). */
export type Pondok = { sedangDiPondok: number; izinAktif: number };

/** Santri yang besok atau sudah mencapai 6 minggu di pondok (KED-05), hanya untuk Admin. */
export type PeringatanEnamMinggu = {
    santriId: string;
    nomor: string | null;
    nama: string;
    kamar: string;
    /** UTC (ISO 8601); ditampilkan dalam WIB. */
    waktuMasuk: string;
    peringatan: 'besok' | 'sudah';
    lewatHari: number;
};

/** Label peringatan: H-1, hari H, atau berapa hari sudah terlewat. */
export function labelEnamMinggu(baris: PeringatanEnamMinggu): string {
    if (baris.peringatan === 'besok') return 'Besok 6 minggu';
    if (baris.lewatHari === 0) return 'Hari ini 6 minggu';
    return `Sudah 6 minggu · lewat ${formatAngka(baris.lewatHari)} hari`;
}

export type Aktivitas = { waktu: string; pelaku: string | null; aksi: string };

export const NAMA_BULAN_PENDEK = [
    'Jan',
    'Feb',
    'Mar',
    'Apr',
    'Mei',
    'Jun',
    'Jul',
    'Agu',
    'Sep',
    'Okt',
    'Nov',
    'Des',
] as const;

/** Angka dengan pemisah ribuan titik, misalnya 44.120. */
export function formatAngka(nilai: number): string {
    return nilai.toLocaleString('id-ID');
}

/** Lebar atau tinggi batang dalam persen dari nilai terbesar; batang berisi tetap terlihat. */
export function persenBatang(nilai: number, terbesar: number): number {
    if (terbesar <= 0 || nilai <= 0) return 0;
    return Math.max(4, Math.round((nilai / terbesar) * 100));
}
