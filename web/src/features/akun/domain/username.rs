use crate::bersama::KodeKesalahan;

const PANJANG_MIN: usize = 3;
const PANJANG_MAKS: usize = 32;

/// Username akun: 3–32 huruf kecil, angka, titik, garis bawah, atau strip (D-54). Disimpan dalam
/// huruf kecil agar login tidak peka huruf besar.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Username(String);

#[derive(Debug, thiserror::Error)]
#[error("username tidak valid")]
pub struct UsernameTidakValid;

impl KodeKesalahan for UsernameTidakValid {
    fn kode(&self) -> &'static str {
        "username_tidak_valid"
    }
}

impl Username {
    pub fn dari(teks: &str) -> Result<Self, UsernameTidakValid> {
        let bersih = teks.trim().to_lowercase();
        let panjang_sah = (PANJANG_MIN..=PANJANG_MAKS).contains(&bersih.chars().count());
        if !panjang_sah || !bersih.chars().all(is_karakter_username) {
            return Err(UsernameTidakValid);
        }
        Ok(Self(bersih))
    }

    pub fn nilai(&self) -> &str {
        &self.0
    }
}

fn is_karakter_username(karakter: char) -> bool {
    karakter.is_ascii_lowercase()
        || karakter.is_ascii_digit()
        || matches!(karakter, '.' | '_' | '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auth_01_menyimpan_username_dalam_huruf_kecil_tanpa_spasi_tepi() {
        let username = Username::dari("  Admin.Pusat ").unwrap();

        assert_eq!(username.nilai(), "admin.pusat");
    }

    #[test]
    fn auth_02_menerima_huruf_angka_titik_garis_bawah_dan_strip() {
        assert!(Username::dari("dpd_malang-2.a").is_ok());
    }

    #[test]
    fn auth_02_menolak_username_berspasi_atau_berkarakter_lain() {
        assert!(Username::dari("admin pusat").is_err());
        assert!(Username::dari("admin@pusat").is_err());
        assert!(Username::dari("ádmin").is_err());
    }

    #[test]
    fn auth_02_menolak_username_kurang_dari_3_atau_lebih_dari_32_karakter() {
        assert!(Username::dari("ab").is_err());
        assert!(Username::dari("abc").is_ok());
        assert!(Username::dari(&"a".repeat(32)).is_ok());
        assert!(Username::dari(&"a".repeat(33)).is_err());
    }
}
