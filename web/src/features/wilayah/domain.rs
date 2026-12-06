use std::future::Future;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tingkat {
    Provinsi,
    Kabkota,
    Kecamatan,
    Desa,
}

impl Tingkat {
    pub fn nama(self) -> &'static str {
        match self {
            Self::Provinsi => "provinsi",
            Self::Kabkota => "kabkota",
            Self::Kecamatan => "kecamatan",
            Self::Desa => "desa",
        }
    }

    fn dari_panjang_kode(panjang: usize) -> Option<Self> {
        match panjang {
            2 => Some(Self::Provinsi),
            4 => Some(Self::Kabkota),
            6 => Some(Self::Kecamatan),
            10 => Some(Self::Desa),
            _ => None,
        }
    }

    fn panjang_kode_induk(self) -> Option<usize> {
        match self {
            Self::Provinsi => None,
            Self::Kabkota => Some(2),
            Self::Kecamatan => Some(4),
            Self::Desa => Some(6),
        }
    }
}

/// Kode wilayah Kemendagri tanpa titik (`3517012001`). Kode yang tidak valid tidak bisa dibuat.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct KodeWilayah {
    nilai: String,
    tingkat: Tingkat,
}

impl KodeWilayah {
    pub fn dari(kode: &str) -> Result<Self, KodeWilayahTidakValid> {
        let nilai = kode.replace('.', "");
        let tingkat = nilai
            .bytes()
            .all(|huruf| huruf.is_ascii_digit())
            .then(|| Tingkat::dari_panjang_kode(nilai.len()))
            .flatten()
            .ok_or_else(|| KodeWilayahTidakValid(kode.to_owned()))?;
        Ok(Self { nilai, tingkat })
    }

    pub fn nilai(&self) -> &str {
        &self.nilai
    }

    pub fn tingkat(&self) -> Tingkat {
        self.tingkat
    }

    pub fn induk(&self) -> Option<Self> {
        let panjang = self.tingkat.panjang_kode_induk()?;
        let nilai = self.nilai[..panjang].to_owned();
        let tingkat = Tingkat::dari_panjang_kode(panjang)?;
        Some(Self { nilai, tingkat })
    }
}

/// Kode wilayah adalah data publik, jadi boleh ikut dalam pesan.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("kode wilayah tidak valid: {0:?}")]
pub struct KodeWilayahTidakValid(pub String);

impl KodeKesalahan for KodeWilayahTidakValid {
    fn kode(&self) -> &'static str {
        "kode_wilayah_tidak_valid"
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wilayah {
    pub kode: KodeWilayah,
    pub nama: String,
}

/// Kab/kota beserta nama provinsinya, untuk pilihan di formulir.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kabkota {
    pub kode: KodeWilayah,
    pub nama: String,
    pub nama_provinsi: String,
}

/// Port penyimpanan wilayah.
pub trait RepositoriWilayah {
    /// Menyimpan semua wilayah sekaligus: semuanya tersimpan atau tidak satu pun. Kode yang sudah
    /// ada diperbarui namanya; kode tidak pernah dihapus (WIL-01).
    fn simpan_semua(
        &self,
        wilayah: &[Wilayah],
    ) -> impl Future<Output = Result<(), GalatPenyimpanan>> + Send;

    fn temukan(
        &self,
        kode: &KodeWilayah,
    ) -> impl Future<Output = Result<Option<Wilayah>, GalatPenyimpanan>> + Send;

    /// Semua kab/kota, urut menurut provinsi lalu nama.
    fn daftar_kabkota(&self)
    -> impl Future<Output = Result<Vec<Kabkota>, GalatPenyimpanan>> + Send;

    /// Wilayah satu tingkat di bawah induk, urut nama; tanpa induk: semua provinsi.
    fn daftar_anak(
        &self,
        induk: Option<&KodeWilayah>,
    ) -> impl Future<Output = Result<Vec<Wilayah>, GalatPenyimpanan>> + Send;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kode(nilai: &str) -> KodeWilayah {
        KodeWilayah::dari(nilai).unwrap()
    }

    #[test]
    fn wil_01_menyimpan_kode_tanpa_titik() {
        assert_eq!(kode("35.17.01.2001").nilai(), "3517012001");
    }

    #[test]
    fn wil_01_menentukan_tingkat_dari_panjang_kode() {
        assert_eq!(kode("35").tingkat(), Tingkat::Provinsi);
        assert_eq!(kode("3517").tingkat(), Tingkat::Kabkota);
        assert_eq!(kode("351701").tingkat(), Tingkat::Kecamatan);
        assert_eq!(kode("3517012001").tingkat(), Tingkat::Desa);
    }

    #[test]
    fn wil_01_menurunkan_kode_induk_satu_tingkat_di_atasnya() {
        assert_eq!(kode("3517012001").induk(), Some(kode("351701")));
        assert_eq!(kode("351701").induk(), Some(kode("3517")));
        assert_eq!(kode("3517").induk(), Some(kode("35")));
    }

    #[test]
    fn wil_01_provinsi_tidak_punya_induk() {
        assert_eq!(kode("35").induk(), None);
    }

    #[test]
    fn wil_01_menolak_kode_yang_bukan_kode_wilayah() {
        for salah in ["", "3", "351", "35170120", "35a7", "351701200123", "３５"] {
            assert_eq!(
                KodeWilayah::dari(salah),
                Err(KodeWilayahTidakValid(salah.to_owned()))
            );
        }
    }

    #[test]
    fn wil_01_memberi_kode_kesalahan_yang_stabil() {
        assert_eq!(
            KodeWilayahTidakValid(String::new()).kode(),
            "kode_wilayah_tidak_valid"
        );
    }
}
