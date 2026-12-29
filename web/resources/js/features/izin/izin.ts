// Bentuk props izin dari server (IZN-01 s.d. IZN-03) dan label statusnya.

export type StatusIzin = 'aktif' | 'dipakai' | 'kedaluwarsa' | 'dibatalkan';

/** Waktu dalam UTC (ISO 8601); ditampilkan dalam WIB. */
export type IzinAktif = { id: string; diterbitkanAt: string; kedaluwarsaAt: string };

/** Izin aktif santri dan alasan izin baru tidak bisa terbit, bila ada. */
export type IzinSantri = {
    aktif: IzinAktif | null;
    penolakan: { kode: string; pesan: string } | null;
};

export const LABEL_STATUS_IZIN: Record<StatusIzin, string> = {
    aktif: 'Aktif',
    dipakai: 'Dipakai',
    kedaluwarsa: 'Kedaluwarsa',
    dibatalkan: 'Dibatalkan',
};
