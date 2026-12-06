use crate::features::wilayah::domain::KodeWilayah;

/// Wilayah data yang boleh dibaca dan diubah pengguna yang login (AUTH-03, PRIV-03, D-55).
/// Setiap query santri di repositori menerima cakupan ini sebagai parameter wajib, sehingga
/// pengecekan yang terlupa tidak mungkin: tanpa cakupan, query tidak bisa dipanggil.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CakupanWilayah {
    /// Admin: semua wilayah.
    Semua,
    /// DPD: hanya santri yang domisili terkininya di kab/kota DPD-nya.
    Kabkota(KodeWilayah),
}

impl CakupanWilayah {
    /// Kab/kota pembatas untuk query, atau `None` bila tidak dibatasi.
    pub fn kode_kabkota(&self) -> Option<&KodeWilayah> {
        match self {
            Self::Semua => None,
            Self::Kabkota(kode) => Some(kode),
        }
    }

    /// Apakah data berdomisili di kab/kota itu boleh diakses.
    pub fn is_mencakup(&self, kode_kabkota: &KodeWilayah) -> bool {
        match self {
            Self::Semua => true,
            Self::Kabkota(kode) => kode == kode_kabkota,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kode(nilai: &str) -> KodeWilayah {
        KodeWilayah::dari(nilai).unwrap()
    }

    #[test]
    fn auth_03_admin_mencakup_semua_kabkota() {
        assert!(CakupanWilayah::Semua.is_mencakup(&kode("3507")));
        assert_eq!(CakupanWilayah::Semua.kode_kabkota(), None);
    }

    #[test]
    fn auth_03_dpd_hanya_mencakup_kabkota_dpd_nya() {
        let cakupan = CakupanWilayah::Kabkota(kode("3507"));

        assert!(cakupan.is_mencakup(&kode("3507")));
        assert!(!cakupan.is_mencakup(&kode("3573")));
        assert_eq!(cakupan.kode_kabkota(), Some(&kode("3507")));
    }
}
