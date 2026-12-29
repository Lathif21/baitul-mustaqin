// Riwayat penghuni kamar dari server (KMR-02, D-87). Waktu dalam ISO UTC; tampil dalam WIB.
export type ModeRiwayat = 'waktu' | 'rentang';

export interface PilihanRiwayat {
    mode: ModeRiwayat;
    /** "YYYY-MM-DDTHH:mm" dalam WIB. */
    waktu: string | null;
    /** "YYYY-MM-DD" dalam WIB, inklusif. */
    dari: string | null;
    sampai: string | null;
}

export interface PenghuniKamar {
    kedatanganId: string;
    santriId: string;
    nomor: string | null;
    nama: string;
    kabkota: string;
    waktuMasuk: string;
    waktuKeluar: string | null;
}
