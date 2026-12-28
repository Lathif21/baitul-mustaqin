// Satu fungsi bertipe per perintah Tauri (vue.md); komponen tidak memanggil `invoke` langsung.
import { invoke } from '@tauri-apps/api/core';

/** Galat dari perintah Rust: `kode` stabil, `pesan` siap tampil. */
export type PesanGalat = { kode: string; pesan: string };

export type StatusAplikasi = { versi: string; versi_skema: number };

export type RingkasanSantri = {
    id: string;
    nomor_santri: string | null;
    nama: string;
    jenis_kelamin: 'L' | 'P';
    tanggal_lahir: string | null;
    /** Tanda terimanya bisa dicetak ulang (TTP-02). */
    is_penitipan_aktif: boolean;
};

export type HasilCari = { santri: RingkasanSantri[]; ada_lainnya: boolean };

export type HasilScan =
    | { jenis: 'kartu_santri'; santri: RingkasanSantri }
    | { jenis: 'data_belum_tersinkron' }
    | { jenis: 'tanda_terima'; kode: string }
    | { jenis: 'tidak_dikenal' };

export function statusAplikasi(): Promise<StatusAplikasi> {
    return invoke<StatusAplikasi>('status_aplikasi');
}

export function pindai(isi: string): Promise<HasilScan> {
    return invoke<HasilScan>('pindai', { isi });
}

/** Tanggal lahir `YYYY-MM-DD`, atau kosong untuk pencarian nomor santri. */
export function cariSantri(kata: string, tanggalLahir: string): Promise<HasilCari> {
    return invoke<HasilCari>('cari_santri', { kata, tanggalLahir: tanggalLahir || null });
}

export function isPesanGalat(nilai: unknown): nilai is PesanGalat {
    return typeof nilai === 'object' && nilai !== null && 'kode' in nilai && 'pesan' in nilai;
}

/** Pesan galat untuk layar, dengan cadangan bila galat bukan dari perintah Rust. */
export function pesanDari(galat: unknown, cadangan: string): string {
    return isPesanGalat(galat) ? galat.pesan : cadangan;
}

export type Kamar = { id: string; nomor: string };
export type LokerLokal = { id: string; kode: string; penitipan_aktif: number };
export type JenisBarang = { id: string; nama: string };

export type PilihanMasuk = {
    kamar: Kamar[];
    loker: LokerLokal[];
    saran_loker_id: string | null;
    jenis_barang: JenisBarang[];
};

export type BarangDititipkan = {
    jenis_barang_id: string;
    jumlah: number;
    keterangan: string | null;
};

export type PermintaanScanMasuk = {
    santri_id: string;
    kamar_id: string;
    penitipan: { loker_id: string; barang: BarangDititipkan[] } | null;
};

export type HasilCatatMasuk = { kedatangan_id: string; kode_tanda_terima: string | null };

/** KED-01: periksa aturan scan masuk lalu ambil pilihan kamar, loker, dan jenis barang. */
export function periksaScanMasuk(santriId: string): Promise<PilihanMasuk> {
    return invoke<PilihanMasuk>('periksa_scan_masuk', { santriId });
}

/** KED-01, TTP-01: catat scan masuk beserta penitipannya (bila ada). */
export function catatScanMasuk(permintaan: PermintaanScanMasuk): Promise<HasilCatatMasuk> {
    return invoke<HasilCatatMasuk>('catat_scan_masuk', { permintaan });
}

/** TTP-01: jenis barang baru dari dropdown, juga saat offline. */
export function tambahJenisBarang(nama: string): Promise<JenisBarang> {
    return invoke<JenisBarang>('tambah_jenis_barang', { nama });
}

export type BarangLokal = { jenis: string; jumlah: number; keterangan: string | null };

export type PenitipanLokal = { id: string; loker_kode: string; barang: BarangLokal[] };

export type PilihanKeluar = {
    kedatangan_id: string;
    kamar_nomor: string;
    waktu_masuk: string;
    is_keluar_sebelum_seminggu: boolean;
    penitipan: PenitipanLokal | null;
};

/** Bukti barang dikembalikan; kode tanda terima tanpa awalan TT- (D-28). */
export type KonfirmasiPengambilan =
    | { cara: 'tanda_terima'; kode: string }
    | { cara: 'kartu_santri'; santri_id: string };

export type PermintaanScanKeluar = {
    santri_id: string;
    alasan_keluar_awal: string | null;
    pengambilan: KonfirmasiPengambilan | null;
};

export type HasilCatatKeluar = { kedatangan_id: string };

/** KED-02: kedatangan aktif santri beserta penitipannya. */
export function periksaScanKeluar(santriId: string): Promise<PilihanKeluar> {
    return invoke<PilihanKeluar>('periksa_scan_keluar', { santriId });
}

/** TTP-03: cocokkan tanda terima atau kartu santri dengan penitipan santri ini. */
export function cocokkanPengambilan(
    santriId: string,
    konfirmasi: KonfirmasiPengambilan,
): Promise<void> {
    return invoke<void>('cocokkan_pengambilan', { santriId, konfirmasi });
}

/** KED-02, TTP-03: catat scan keluar beserta pengambilan barang. */
export function catatScanKeluar(permintaan: PermintaanScanKeluar): Promise<HasilCatatKeluar> {
    return invoke<HasilCatatKeluar>('catat_scan_keluar', { permintaan });
}

/** TTP-02: cetak (ulang) tanda terima penitipan aktif santri ke printer struk. */
export function cetakTandaTerima(santriId: string): Promise<void> {
    return invoke<void>('cetak_tanda_terima', { santriId });
}

/** Sesi Admin di pos (AUTH-06); `is_offline` bila login memakai salinan lokal (OP-13). */
export type InfoSesi = { nama_tampilan: string; berakhir_at: string; is_offline: boolean };

export function masuk(username: string, password: string): Promise<InfoSesi> {
    return invoke<InfoSesi>('masuk', { username, password });
}

export function keluar(): Promise<void> {
    return invoke<void>('keluar');
}

export function sesiSaatIni(): Promise<InfoSesi | null> {
    return invoke<InfoSesi | null>('sesi_saat_ini');
}

/** Indikator sinkron (OFF-03); `nama_perangkat` kosong berarti perangkat belum dipasang. */
export type StatusSinkron = {
    nama_perangkat: string | null;
    is_online: boolean;
    kode_galat: string | null;
    jumlah_antrean: number;
    jumlah_perlu_ditinjau: number;
    sinkron_terakhir_at: string | null;
};

export type RingkasanSinkron = { diterima: number; ditolak: number };

export type AksiDitolak = { id: string; jenis: string; terjadi_at: string; kode: string };

export function statusSinkron(): Promise<StatusSinkron> {
    return invoke<StatusSinkron>('status_sinkron');
}

/** D-93: token diperiksa ke server, disimpan di Windows, lalu data ditarik penuh. */
export function pasangPerangkat(alamatServer: string, token: string): Promise<RingkasanSinkron> {
    return invoke<RingkasanSinkron>('pasang_perangkat', { alamatServer, token });
}

export function sinkronkanSekarang(): Promise<RingkasanSinkron> {
    return invoke<RingkasanSinkron>('sinkronkan_sekarang');
}

export function daftarPerluDitinjau(): Promise<AksiDitolak[]> {
    return invoke<AksiDitolak[]>('daftar_perlu_ditinjau');
}

export function sudahDitinjau(aksiId: string): Promise<void> {
    return invoke<void>('sudah_ditinjau', { aksiId });
}

export type InfoPembaruan = { versi: string; catatan: string };
export type StatusPembaruan =
    | ({ status: 'tersedia' } & InfoPembaruan)
    | { status: 'terbaru' }
    | { status: 'tidak_diperiksa' };

/** D-98: perintah plugin `pembaruan` di dalam aplikasi; offline menjadi `tidak_diperiksa`. */
export function periksaPembaruan(): Promise<StatusPembaruan> {
    return invoke<StatusPembaruan>('plugin:pembaruan|periksa');
}

/** Sinkron sekali, lalu memasang; di Windows aplikasi ditutup dan dibuka lagi oleh installer. */
export function pasangPembaruan(): Promise<void> {
    return invoke<void>('plugin:pembaruan|pasang');
}

export type StatusBitLocker = 'aktif' | 'tidak_aktif' | 'tidak_diketahui';

/** D-99: status BitLocker drive folder data pos; bila tak terbaca menjadi `tidak_diketahui`. */
export function statusBitLocker(): Promise<StatusBitLocker> {
    return invoke<StatusBitLocker>('plugin:enkripsi|status_bitlocker');
}
