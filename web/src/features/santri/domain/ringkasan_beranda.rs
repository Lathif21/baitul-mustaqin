//! Ringkasan beranda (D-68): angka santri, grafik pendaftaran santri baru, sebaran wilayah, dan
//! santri baru terakhir, semuanya dalam cakupan pengguna (D-55).

use std::future::Future;
use std::time::SystemTime;

use crate::bersama::{GalatPenyimpanan, Tanggal};
use crate::features::akun::domain::CakupanWilayah;

/// Banyaknya wilayah di sebaran dan santri di daftar santri baru terakhir.
pub const BATAS_DAFTAR_BERANDA: usize = 5;

/// Satu bulan kalender WIB, misalnya untuk "didaftarkan bulan ini".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BulanWib {
    tahun: i32,
    bulan: u8,
}

impl BulanWib {
    pub fn dari_tanggal(tanggal: Tanggal) -> Self {
        Self {
            tahun: tanggal.tahun(),
            bulan: tanggal.bulan(),
        }
    }

    pub fn tahun(self) -> i32 {
        self.tahun
    }

    /// 1 = Januari.
    pub fn bulan(self) -> u8 {
        self.bulan
    }

    pub fn sebelumnya(self) -> Self {
        match self.bulan {
            1 => Self {
                tahun: self.tahun - 1,
                bulan: 12,
            },
            bulan => Self {
                bulan: bulan - 1,
                ..self
            },
        }
    }

    pub fn berikutnya(self) -> Self {
        match self.bulan {
            12 => Self {
                tahun: self.tahun + 1,
                bulan: 1,
            },
            bulan => Self {
                bulan: bulan + 1,
                ..self
            },
        }
    }
}

/// Tahun yang ditampilkan grafik dan pilihan tahunnya, terbaru lebih dulu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TahunGrafik {
    pub terpilih: i32,
    pub pilihan: Vec<i32>,
}

/// Pilihan tahun dimulai dari tahun santri baru pertama sampai tahun ini; tahun yang diminta di
/// luar pilihan diganti tahun ini.
pub fn tahun_grafik(
    diminta: Option<i32>,
    tahun_pertama: Option<i32>,
    tahun_ini: i32,
) -> TahunGrafik {
    let paling_awal = tahun_pertama.unwrap_or(tahun_ini).min(tahun_ini);
    let pilihan: Vec<i32> = (paling_awal..=tahun_ini).rev().collect();
    let terpilih = diminta
        .filter(|tahun| pilihan.contains(tahun))
        .unwrap_or(tahun_ini);
    TahunGrafik { terpilih, pilihan }
}

/// Tingkat wilayah sebaran: Admin melihat kab/kota, DPD melihat kecamatan di kab/kota-nya.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TingkatSebaran {
    Kabkota,
    Kecamatan,
}

impl TingkatSebaran {
    pub fn untuk(cakupan: &CakupanWilayah) -> Self {
        match cakupan {
            CakupanWilayah::Semua => Self::Kabkota,
            CakupanWilayah::Kabkota(_) => Self::Kecamatan,
        }
    }

    pub fn kode(self) -> &'static str {
        match self {
            Self::Kabkota => "kabkota",
            Self::Kecamatan => "kecamatan",
        }
    }
}

/// Angka santri dalam cakupan, data lama ikut dihitung.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AngkaSantri {
    pub total: u64,
    pub putra: u64,
    pub putri: u64,
    /// Tanpa foto, tanpa NIK, atau kedatangan sebelumnya belum diisi.
    pub belum_lengkap: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JumlahWilayah {
    pub nama: String,
    pub jumlah: u64,
}

/// Santri baru yang terakhir didaftarkan.
#[derive(Clone, PartialEq, Eq)]
pub struct SantriBaruTerakhir {
    pub id: String,
    pub nomor: Option<String>,
    pub nama: String,
    pub nama_kabkota: Option<String>,
    pub didaftarkan: SystemTime,
}

/// Isi tidak ditampilkan di Debug: berisi nama (PRIV-01).
impl std::fmt::Debug for SantriBaruTerakhir {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SantriBaruTerakhir(..)")
    }
}

/// Jumlah santri baru per bulan, Januari sampai Desember.
pub type PendaftaranPerBulan = [u64; 12];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingkasanBeranda {
    pub angka: AngkaSantri,
    pub didaftarkan_bulan_ini: u64,
    pub didaftarkan_bulan_lalu: u64,
    pub tahun_grafik: TahunGrafik,
    pub pendaftaran_per_bulan: PendaftaranPerBulan,
    pub tingkat_sebaran: TingkatSebaran,
    pub sebaran: Vec<JumlahWilayah>,
    pub santri_baru_terakhir: Vec<SantriBaruTerakhir>,
}

/// Port pembaca ringkasan beranda. Santri baru = santri yang tidak dibuat oleh impor; santri yang
/// dihapus lunak tidak dihitung. Setiap query menerima cakupan wajib (D-55).
pub trait RepositoriRingkasanBeranda {
    fn angka(
        &self,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<AngkaSantri, GalatPenyimpanan>> + Send;

    fn didaftarkan_pada(
        &self,
        bulan: BulanWib,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<u64, GalatPenyimpanan>> + Send;

    /// Tahun WIB santri baru pertama, bila ada.
    fn tahun_pendaftaran_pertama(
        &self,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<Option<i32>, GalatPenyimpanan>> + Send;

    fn pendaftaran_per_bulan(
        &self,
        tahun: i32,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<PendaftaranPerBulan, GalatPenyimpanan>> + Send;

    /// Paling banyak [`BATAS_DAFTAR_BERANDA`] wilayah, terbanyak lebih dulu.
    fn sebaran(
        &self,
        tingkat: TingkatSebaran,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<Vec<JumlahWilayah>, GalatPenyimpanan>> + Send;

    /// Paling banyak [`BATAS_DAFTAR_BERANDA`] santri baru, terbaru lebih dulu.
    fn santri_baru_terakhir(
        &self,
        cakupan: &CakupanWilayah,
    ) -> impl Future<Output = Result<Vec<SantriBaruTerakhir>, GalatPenyimpanan>> + Send;
}

#[cfg(test)]
#[path = "ringkasan_beranda_tests.rs"]
mod tests;
