//! Domain santri: pendaftaran (SAN-01), nomor santri (SAN-02), pencarian (SAN-03), domisili
//! (SAN-04), profil dan kedatangan sebelumnya (SAN-05, SAN-06), foto (FOTO-02), dan ringkasan
//! beranda (D-68), calon duplikat (SAN-07).

mod calon_duplikat;
mod domisili;
mod foto;
mod hapus_data;
mod jenis_kelamin;
mod kedatangan_sebelumnya;
mod kontak;
mod lengkapi_nik;
mod nomor_santri;
mod pencarian;
mod pendaftaran;
mod periksa_isian;
mod profil;
mod ringkasan_beranda;
mod santri_lama;
mod sidik_dihapus;
mod ubah_data;

use std::future::Future;

use crate::bersama::{GalatPenyimpanan, Tanggal};
use crate::features::akun::domain::CakupanWilayah;
use crate::features::wilayah::domain::KodeWilayah;

pub use calon_duplikat::{
    AlasanDuplikat, BATAS_DAFTAR_DUPLIKAT, CalonDuplikat, Dipertahankan, Penggabungan,
};
pub use domisili::{
    AlamatDomisili, DomisiliPindahan, DomisiliTerkini, TanggalPindahTidakSah, akhir_domisili_lama,
};
pub use foto::{
    FotoTidakSah, TINGGI_FOTO_MAKS, TINGGI_FOTO_MIN, UkuranGambar, periksa_foto, ukuran_gambar,
};
pub use hapus_data::{PenghalangHapus, RepositoriHapusSantri, SantriUntukHapus, periksa_hapus};
pub use jenis_kelamin::JenisKelamin;
pub use kedatangan_sebelumnya::batas_wajar;
pub use kontak::{Email, EmailTidakValid, NoHp, NoHpTidakValid};
pub use lengkapi_nik::{NikDilengkapi, SantriUntukNik};
pub use nomor_santri::{GagalSusunNomor, NomorSantri, NomorSantriTidakValid, URUTAN_TERAKHIR};
pub use pencarian::{
    BATAS_HASIL_CARI, DomisiliTampil, HasilCari, KataKunciSantri, KataKunciTidakSah,
    PANJANG_NAMA_MIN, RingkasanSantri, RiwayatDomisili,
};
pub use pendaftaran::{
    AlamatRapi, BidangSantri, DataSantriBaru, DomisiliBaru, GalatBidang, IsianDomisili, IsianSah,
    Kontak, Persetujuan, SantriBaru,
};
pub use periksa_isian::{
    IdentitasSah, IsianIdentitas, periksa_identitas, periksa_isian, rapikan_alamat,
};
pub use profil::{
    BarisDaftar, DataDiriProfil, FilterDaftar, HalamanDaftar, KedatanganProfil, ProfilSantri,
    SaringanDaftar, UKURAN_HALAMAN_DAFTAR,
};
pub use ringkasan_beranda::{
    AngkaSantri, BATAS_DAFTAR_BERANDA, BulanWib, JumlahWilayah, PendaftaranPerBulan,
    RepositoriRingkasanBeranda, RingkasanBeranda, SantriBaruTerakhir, TahunGrafik, TingkatSebaran,
    tahun_grafik,
};
pub use santri_lama::{
    DomisiliLama, IdentitasLama, KunciSantriLama, SantriLamaAda, SantriLamaBaru,
};
pub use sidik_dihapus::{RepositoriKunciDihapus, isi_sidik};
pub use ubah_data::{DataSantriDiubah, SantriUntukUbah, UbahanSah, UbahanSantri, periksa_ubahan};

#[derive(Debug, thiserror::Error)]
pub enum GagalAmbilUrutan {
    #[error("urutan nomor santri untuk tanggal dan DPD ini sudah habis")]
    Habis,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

/// Penghitung `NNN` per tanggal per DPD (SAN-02). Adaptor database mengambil urutan di dalam
/// transaksi pendaftaran: dua pendaftaran bersamaan tidak pernah mendapat urutan yang sama, dan
/// pendaftaran yang dibatalkan tidak meninggalkan celah.
pub trait RepositoriUrutanNomor {
    fn ambil_berikutnya(
        &self,
        tanggal: &Tanggal,
        kode_dpd: &KodeWilayah,
    ) -> impl Future<Output = Result<u16, GagalAmbilUrutan>> + Send;
}

/// Port penyimpanan santri data lama (IMP-04 s.d. IMP-06): santri dan domisili kab/kotanya dalam
/// satu savepoint, agar NIK yang bentrok tidak membatalkan transaksi pemanggil.
pub trait RepositoriSantriLama {
    fn simpan_lama(
        &self,
        santri: &SantriLamaBaru,
    ) -> impl Future<Output = Result<String, GagalSimpanSantri>> + Send;

    /// Santri dari impor sebelumnya dengan kunci yang sama (IMP-07).
    fn cari_sama(
        &self,
        kunci: &KunciSantriLama,
    ) -> impl Future<Output = Result<Option<SantriLamaAda>, GalatPenyimpanan>> + Send;

    /// Mengisi field santri yang masih kosong dengan data lama; isian yang sudah ada, termasuk
    /// yang diubah di aplikasi, tidak ditimpa (D-71). Domisili tidak diubah.
    fn lengkapi(
        &self,
        id: &str,
        santri: &SantriLamaBaru,
    ) -> impl Future<Output = Result<(), GagalSimpanSantri>> + Send;
}

#[derive(Debug, thiserror::Error)]
pub enum GagalSimpanSantri {
    /// Dua pendaftaran bersamaan dengan NIK yang sama: indeks unik menolak yang kedua (NIK-02).
    #[error("NIK sudah dipakai santri lain")]
    NikSudahDipakai,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

/// Port penyimpanan santri. Query baca menerima cakupan wilayah sebagai parameter wajib (D-55).
pub trait RepositoriSantri {
    /// Menyimpan santri beserta domisili pertamanya; mengembalikan ID santri.
    fn simpan(
        &self,
        santri: &SantriBaru,
    ) -> impl Future<Output = Result<String, GagalSimpanSantri>> + Send;

    /// Santri dalam cakupan yang cocok dengan kata kunci, paling banyak [`BATAS_HASIL_CARI`]
    /// (SAN-03); santri yang dihapus lunak tidak ikut.
    fn cari(
        &self,
        kata: &KataKunciSantri,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<HasilCari, GalatPenyimpanan>> + Send;

    /// Profil santri itu bila ada dan termasuk cakupan (SAN-05, D-55).
    fn profil(
        &self,
        id: &str,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<Option<ProfilSantri>, GalatPenyimpanan>> + Send;

    /// Satu halaman santri dalam cakupan, urut nomor santri (SAN-06); tanpa yang dihapus lunak.
    fn daftar(
        &self,
        filter: &FilterDaftar,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<HalamanDaftar, GalatPenyimpanan>> + Send;

    /// Path foto santri itu bila ada dan termasuk cakupan (PRIV-04).
    fn path_foto(
        &self,
        id: &str,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<Option<String>, GalatPenyimpanan>> + Send;
}

/// Port calon duplikat (SAN-07, D-72). Pasangan dicatat oleh adaptor santri setiap kali santri
/// dibuat atau dilengkapi; baca dibatasi cakupan (D-55): DPD hanya melihat pasangan yang kedua
/// santrinya di wilayahnya.
pub trait RepositoriCalonDuplikat {
    /// Pasangan terbuka, paling lama dulu, paling banyak [`BATAS_DAFTAR_DUPLIKAT`].
    fn daftar_terbuka(
        &self,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<Vec<CalonDuplikat>, GalatPenyimpanan>> + Send;

    fn terbuka(
        &self,
        id: &str,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<Option<CalonDuplikat>, GalatPenyimpanan>> + Send;

    /// Menutup pasangan sebagai bukan duplikat; `false` bila sudah tidak terbuka.
    fn tandai_bukan_duplikat(
        &self,
        calon_id: &str,
        oleh: &str,
    ) -> impl Future<Output = Result<bool, GalatPenyimpanan>> + Send;

    /// Menghapus lunak santri yang tidak dipertahankan, mengisi kolom kosong santri yang
    /// dipertahankan dari datanya, memindahkan baris impornya, dan menutup semua pasangan terbuka
    /// santri yang dihapus; `false` bila pasangan sudah tidak terbuka.
    fn gabungkan(
        &self,
        gabungan: &Penggabungan,
        oleh: &str,
    ) -> impl Future<Output = Result<bool, GalatPenyimpanan>> + Send;
}

/// Port pelengkapan NIK (NIK-03, D-74). `untuk_nik` menerima cakupan wajib (D-55).
pub trait RepositoriLengkapiNik {
    fn untuk_nik(
        &self,
        santri_id: &str,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<Option<SantriUntukNik>, GalatPenyimpanan>> + Send;

    /// Menyimpan NIK hanya bila santri masih tanpa NIK; `false` bila sudah terisi lebih dulu.
    fn simpan_nik(
        &self,
        nik: &NikDilengkapi,
    ) -> impl Future<Output = Result<bool, GagalSimpanSantri>> + Send;
}

/// Port domisili santri (SAN-04). `terkini` menerima cakupan wajib (D-55); adaptor database
/// mengunci baris terkini sampai transaksi selesai, agar dua perubahan bersamaan tidak bertumpuk.
pub trait RepositoriDomisili {
    fn terkini(
        &self,
        santri_id: &str,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<Option<DomisiliTerkini>, GalatPenyimpanan>> + Send;

    /// Menutup domisili lama dan menambah domisili baru sebagai riwayat (D-12).
    fn pindah(
        &self,
        pindahan: &DomisiliPindahan,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;

    /// Mengubah domisili itu tanpa menambah riwayat; tanggal berlakunya tetap.
    fn koreksi(
        &self,
        domisili_id: &str,
        alamat: &AlamatDomisili,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

/// Port jumlah kedatangan sebelumnya (SAN-06). Menyimpan juga menghapus `perlu_cek_kedatangan`,
/// karena Admin sudah memeriksanya; mengembalikan `false` bila santri itu tidak ada.
pub trait RepositoriKedatanganSebelumnya {
    fn simpan(
        &self,
        santri_id: &str,
        jumlah: Option<u32>,
    ) -> impl Future<Output = Result<bool, GalatPenyimpanan>> + Send;
}

/// Port penyimpan file foto di disk privat (PRIV-04).
/// Ubah data santri oleh Admin (D-100); santri yang dihapus lunak tidak ditemukan.
pub trait RepositoriUbahSantri {
    fn untuk_ubah(
        &self,
        id: &str,
    ) -> impl Future<Output = Result<Option<SantriUntukUbah>, GalatPenyimpanan>> + Send;

    /// Menyimpan ubahan dan mencatat ulang calon duplikat (D-72).
    fn simpan_ubahan(
        &self,
        ubahan: &UbahanSantri,
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}

pub trait PenyimpanFoto {
    /// Mengembalikan path file yang tersimpan.
    fn simpan(&self, isi: &[u8]) -> impl Future<Output = Result<String, GalatPenyimpanan>> + Send;

    fn hapus(&self, path: &str) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;
}
