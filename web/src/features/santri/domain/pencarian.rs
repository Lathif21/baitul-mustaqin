use crate::bersama::{KodeKesalahan, Tanggal};
use crate::features::nik::domain::{Nik, StatusNik};
use crate::features::wilayah::domain::KodeWilayah;

use super::{JenisKelamin, NomorSantri};

/// Hasil pencarian paling banyak sekian santri; selebihnya pengguna mempersempit kata kunci.
pub const BATAS_HASIL_CARI: usize = 50;

/// Nama paling pendek yang dicari, agar satu huruf tidak mencocokkan hampir semua santri.
pub const PANJANG_NAMA_MIN: usize = 2;

/// Apa yang dicari (SAN-03, D-61): nomor santri, NIK, atau sebagian nama dengan tanggal lahir.
#[derive(Clone, PartialEq, Eq)]
pub enum KataKunciSantri {
    Nomor(NomorSantri),
    Nik(Nik),
    NamaTanggalLahir {
        nama: String,
        tanggal_lahir: Tanggal,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum KataKunciTidakSah {
    #[error("kata kunci terlalu pendek")]
    TerlaluPendek,
    #[error("nomor santri tidak valid")]
    NomorTidakValid,
    #[error("pencarian nama memerlukan tanggal lahir")]
    TanggalLahirWajib,
}

impl KodeKesalahan for KataKunciTidakSah {
    fn kode(&self) -> &'static str {
        match self {
            Self::TerlaluPendek => "kata_kunci_terlalu_pendek",
            Self::NomorTidakValid => "nomor_santri_tidak_valid",
            Self::TanggalLahirWajib => "tanggal_lahir_wajib_untuk_nama",
        }
    }
}

impl KataKunciSantri {
    /// 13 angka dibaca sebagai nomor santri, 16 angka sebagai NIK, selain itu sebagai nama.
    /// Spasi di awal, di akhir, dan berulang di tengah diabaikan.
    pub fn dari(kata: &str, tanggal_lahir: Option<Tanggal>) -> Result<Self, KataKunciTidakSah> {
        let kata = kata.split_whitespace().collect::<Vec<_>>().join(" ");
        let is_angka = !kata.is_empty() && kata.bytes().all(|b| b.is_ascii_digit());
        match (is_angka, kata.len()) {
            (true, 13) => NomorSantri::dari(&kata)
                .map(Self::Nomor)
                .map_err(|_| KataKunciTidakSah::NomorTidakValid),
            (true, 16) => Nik::dari(&kata)
                .map(Self::Nik)
                .map_err(|_| KataKunciTidakSah::TerlaluPendek),
            _ => nama_dengan_tanggal(kata, tanggal_lahir),
        }
    }
}

fn nama_dengan_tanggal(
    nama: String,
    tanggal_lahir: Option<Tanggal>,
) -> Result<KataKunciSantri, KataKunciTidakSah> {
    if nama.chars().count() < PANJANG_NAMA_MIN {
        return Err(KataKunciTidakSah::TerlaluPendek);
    }
    let tanggal_lahir = tanggal_lahir.ok_or(KataKunciTidakSah::TanggalLahirWajib)?;
    Ok(KataKunciSantri::NamaTanggalLahir {
        nama,
        tanggal_lahir,
    })
}

/// Isi tidak ditampilkan di Debug: berisi nama, nomor, atau NIK (PRIV-01).
impl std::fmt::Debug for KataKunciSantri {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let jenis = match self {
            Self::Nomor(_) => "Nomor",
            Self::Nik(_) => "Nik",
            Self::NamaTanggalLahir { .. } => "NamaTanggalLahir",
        };
        write!(f, "KataKunciSantri::{jenis}(..)")
    }
}

/// Satu baris hasil pencarian: cukup untuk mengenali santri dan membuka ringkasannya.
#[derive(Clone, PartialEq, Eq)]
pub struct RingkasanSantri {
    pub id: String,
    pub nomor: Option<String>,
    pub nama: String,
    pub jenis_kelamin: JenisKelamin,
    pub tanggal_lahir: Option<Tanggal>,
    pub nama_kabkota: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HasilCari {
    pub santri: Vec<RingkasanSantri>,
    /// Ada lebih dari [`BATAS_HASIL_CARI`] santri yang cocok.
    pub ada_lainnya: bool,
}

/// Domisili terkini dengan nama wilayahnya, untuk ditampilkan.
#[derive(Clone, PartialEq, Eq)]
pub struct DomisiliTampil {
    /// Null hanya untuk data lama yang desanya belum cocok.
    pub kode_desa: Option<KodeWilayah>,
    pub nama_desa: Option<String>,
    pub nama_kecamatan: Option<String>,
    pub nama_kabkota: String,
    pub alamat_detail: Option<String>,
    pub rt: Option<String>,
    pub rw: Option<String>,
}

/// Halaman ringkasan santri (SAN-03, D-61); profil lengkap menyusul di SAN-05.
#[derive(Clone, PartialEq, Eq)]
pub struct ProfilRingkas {
    pub santri: RingkasanSantri,
    pub tempat_lahir: Option<String>,
    pub status_nik: StatusNik,
    pub is_ada_foto: bool,
    pub domisili: Option<DomisiliTampil>,
    /// Domisili terbaru lebih dulu (SAN-04); profil di SAN-05 memakai yang sama.
    pub riwayat_domisili: Vec<RiwayatDomisili>,
}

/// Satu domisili dalam riwayat beserta rentang berlakunya; `berlaku_sampai` kosong = terkini.
#[derive(Clone, PartialEq, Eq)]
pub struct RiwayatDomisili {
    pub domisili: DomisiliTampil,
    pub berlaku_sejak: Tanggal,
    pub berlaku_sampai: Option<Tanggal>,
}

macro_rules! debug_tanpa_isi {
    ($($jenis:ty),*) => {$(
        /// Isi tidak ditampilkan di Debug: berisi nama dan alamat (PRIV-01).
        impl std::fmt::Debug for $jenis {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(concat!(stringify!($jenis), "(..)"))
            }
        }
    )*};
}

debug_tanpa_isi!(
    RingkasanSantri,
    DomisiliTampil,
    ProfilRingkas,
    RiwayatDomisili
);

#[cfg(test)]
#[path = "pencarian_tests.rs"]
mod tests;
