//! Ubah data santri oleh Admin (D-100, hak koreksi UU PDP): identitas, kontak, dan foto diperiksa
//! seperti pendaftaran, ditambah aturan yang hanya berlaku untuk santri yang sudah ada.

use crate::bersama::Tanggal;
use crate::features::nik::domain::{BagianTidakCocok, DataPembanding, Nik};

use super::pendaftaran::{BidangSantri, GalatBidang, Kontak};
use super::periksa_isian::{IsianIdentitas, periksa_identitas, teks_opsional};
use super::{JenisKelamin, periksa_foto};

const JENIS_KELAMIN_TERKUNCI: GalatBidang = GalatBidang::kode(
    BidangSantri::JenisKelamin,
    "jenis_kelamin_saat_kedatangan_aktif",
);

/// Isian formulir ubah data apa adanya; foto hanya bila diganti.
pub struct DataSantriDiubah {
    pub nama: String,
    pub jenis_kelamin: JenisKelamin,
    pub tempat_lahir: String,
    pub tanggal_lahir: Tanggal,
    pub pekerjaan: Option<String>,
    pub no_hp: String,
    pub email: Option<String>,
    pub foto: Option<Vec<u8>>,
}

/// Isi tidak ditampilkan di Debug: berisi nama dan kontak (PRIV-01).
impl std::fmt::Debug for DataSantriDiubah {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DataSantriDiubah(..)")
    }
}

/// Keadaan santri yang menentukan apa yang boleh diubah.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SantriUntukUbah {
    pub jenis_kelamin: JenisKelamin,
    pub nik: Option<Nik>,
    pub is_kedatangan_aktif: bool,
    pub foto_path: Option<String>,
}

/// Isian yang lolos pemeriksaan.
pub struct UbahanSah {
    pub nama: String,
    pub tempat_lahir: String,
    pub kontak: Kontak,
    pub pekerjaan: Option<String>,
}

/// Isi tidak ditampilkan di Debug: berisi nama dan kontak (PRIV-01).
impl std::fmt::Debug for UbahanSah {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("UbahanSah(..)")
    }
}

/// Siap disimpan; `foto_path` hanya bila foto diganti.
pub struct UbahanSantri {
    pub santri_id: String,
    pub data: UbahanSah,
    pub jenis_kelamin: JenisKelamin,
    pub tanggal_lahir: Tanggal,
    pub foto_path: Option<String>,
}

/// Semua kesalahan sekaligus: isian seperti pendaftaran, jenis kelamin yang terkunci selama
/// kedatangan aktif (kamar putra/putri), kecocokan dengan NIK (NIK-01), dan foto 3:4 (FOTO-02).
pub fn periksa_ubahan(
    data: &DataSantriDiubah,
    santri: &SantriUntukUbah,
    hari_ini: Tanggal,
) -> Result<UbahanSah, Vec<GalatBidang>> {
    let isian = IsianIdentitas {
        nama: &data.nama,
        tempat_lahir: &data.tempat_lahir,
        tanggal_lahir: data.tanggal_lahir,
        no_hp: &data.no_hp,
        email: data.email.as_deref(),
    };
    let identitas = periksa_identitas(&isian, hari_ini);
    let mut galat = identitas.as_ref().err().cloned().unwrap_or_default();
    galat.extend(galat_keadaan(data, santri));
    match identitas {
        Ok(sah) if galat.is_empty() => Ok(UbahanSah {
            nama: sah.nama,
            tempat_lahir: sah.tempat_lahir,
            kontak: sah.kontak,
            pekerjaan: teks_opsional(data.pekerjaan.as_deref()),
        }),
        Ok(_) | Err(_) => Err(galat),
    }
}

fn galat_keadaan(data: &DataSantriDiubah, santri: &SantriUntukUbah) -> Vec<GalatBidang> {
    let mut galat = Vec::new();
    if santri.is_kedatangan_aktif && data.jenis_kelamin != santri.jenis_kelamin {
        galat.push(JENIS_KELAMIN_TERKUNCI);
    }
    if let Some(nik) = &santri.nik {
        galat.extend(galat_nik(nik, data));
    }
    if let Some(Err(salah)) = data.foto.as_deref().map(periksa_foto) {
        galat.push(GalatBidang::baru(BidangSantri::Foto, &salah));
    }
    galat
}

fn galat_nik(nik: &Nik, data: &DataSantriDiubah) -> Vec<GalatBidang> {
    let pembanding = DataPembanding {
        tanggal_lahir: data.tanggal_lahir,
        jenis_kelamin: data.jenis_kelamin,
    };
    let bidang = |bagian: BagianTidakCocok| match bagian {
        BagianTidakCocok::TanggalLahir => BidangSantri::TanggalLahir,
        BagianTidakCocok::JenisKelamin => BidangSantri::JenisKelamin,
        BagianTidakCocok::Kecamatan => BidangSantri::Nik,
    };
    let tidak_cocok = nik.bagian_tidak_cocok(&pembanding);
    let galat = |bagian| GalatBidang::baru(bidang(bagian), &bagian);
    tidak_cocok.into_iter().map(galat).collect()
}

#[cfg(test)]
#[path = "ubah_data_tests.rs"]
mod tests;
