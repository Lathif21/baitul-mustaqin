import type { Lama } from '@baitul-mustaqin/ui';

// SAN-05, D-82: kedatangan di profil santri, sesuai props dari server.
export type Barang = { jenis: string; jumlah: number; keterangan: string | null };

export type Penitipan = { loker: string; dititipkanAt: string; barang: Barang[] };

export type DataKedatanganAktif = {
    kamar: string;
    waktuMasuk: string;
    lama: Lama;
    penitipan: Penitipan | null;
};

export type BarisKedatangan = {
    id: string;
    urutan: string;
    kamar: string;
    waktuMasuk: string;
    waktuKeluar: string | null;
    lama: Lama;
    alasanKeluarAwal: string | null;
};

export type Kedatangan = {
    tanggalMasukPertama: string | null;
    sebelumnya: number | null;
    perluCek: boolean;
    status: string;
    aktif: DataKedatanganAktif | null;
    riwayat: BarisKedatangan[];
};
