use std::time::SystemTime;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};

use super::domain::{
    AkunBaru, AkunMasuk, GagalSimpanPengguna, PemeriksaKredensial, RepositoriKunci,
    RepositoriPengguna, StatusKunci, Username,
};

#[derive(Debug, thiserror::Error)]
pub enum GagalMasuk {
    /// Satu pesan untuk username salah, password salah, dan akun nonaktif (AUTH-01).
    #[error("username atau password salah")]
    KredensialSalah,
    #[error("terlalu banyak percobaan gagal")]
    Terkunci,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalMasuk {
    fn kode(&self) -> &'static str {
        match self {
            Self::KredensialSalah => "kredensial_salah",
            Self::Terkunci => "akun_terkunci",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

/// Login dengan username dan password, dengan kunci akun OP-08 (AUTH-01).
pub struct Masuk<K, R> {
    kredensial: K,
    kunci: R,
}

impl<K: PemeriksaKredensial + Sync, R: RepositoriKunci + Sync> Masuk<K, R> {
    pub fn new(kredensial: K, kunci: R) -> Self {
        Self { kredensial, kunci }
    }

    /// Selama terkunci, password tidak diperiksa sama sekali.
    pub async fn jalankan(
        &self,
        username: &Username,
        sekarang: SystemTime,
    ) -> Result<K::Akun, GagalMasuk> {
        let status = self.kunci.baca(username).await?;
        if status.is_terkunci(sekarang) {
            return Err(GagalMasuk::Terkunci);
        }
        match self.kredensial.periksa(username).await? {
            Some(akun) if akun.is_aktif() => {
                if status != StatusKunci::default() {
                    self.kunci.simpan(username, StatusKunci::default()).await?;
                }
                Ok(akun)
            }
            Some(_) | None => {
                let baru = status.setelah_gagal(sekarang);
                self.kunci.simpan(username, baru).await?;
                Err(alasan_gagal(baru, sekarang))
            }
        }
    }
}

fn alasan_gagal(status: StatusKunci, sekarang: SystemTime) -> GagalMasuk {
    if status.is_terkunci(sekarang) {
        return GagalMasuk::Terkunci;
    }
    GagalMasuk::KredensialSalah
}

#[derive(Debug, thiserror::Error)]
pub enum GagalBuatAkun {
    #[error("nama tampilan kosong")]
    NamaTampilanKosong,
    #[error("username sudah dipakai")]
    UsernameSudahAda,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalBuatAkun {
    fn kode(&self) -> &'static str {
        match self {
            Self::NamaTampilanKosong => "nama_tampilan_kosong",
            Self::UsernameSudahAda => "username_sudah_ada",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

impl From<GagalSimpanPengguna> for GagalBuatAkun {
    fn from(galat: GagalSimpanPengguna) -> Self {
        match galat {
            GagalSimpanPengguna::UsernameSudahAda => Self::UsernameSudahAda,
            GagalSimpanPengguna::Penyimpanan(galat) => Self::Penyimpanan(galat),
        }
    }
}

/// Membuat akun dengan password yang sudah disiapkan pemanggil (Admin pertama: D-51).
pub struct BuatAkun<P> {
    pengguna: P,
}

impl<P: RepositoriPengguna> BuatAkun<P> {
    pub fn new(pengguna: P) -> Self {
        Self { pengguna }
    }

    pub async fn jalankan(&self, akun: &AkunBaru, password: &str) -> Result<(), GagalBuatAkun> {
        if akun.nama_tampilan.trim().is_empty() {
            return Err(GagalBuatAkun::NamaTampilanKosong);
        }
        Ok(self.pengguna.buat(akun, password).await?)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::features::akun::domain::Role;
    use crate::features::akun::memori::{
        AkunUji, KredensialMemori, RepositoriKunciMemori, RepositoriPenggunaMemori,
    };

    fn pukul(detik: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000 + detik)
    }

    fn admin() -> Username {
        Username::dari("admin").unwrap()
    }

    fn aktif() -> Option<AkunUji> {
        Some(AkunUji { aktif: true })
    }

    async fn gagal_berulang(kunci: &RepositoriKunciMemori, kali: u32) {
        let masuk = Masuk::new(KredensialMemori(None), kunci);
        for _ in 0..kali {
            let _ = masuk.jalankan(&admin(), pukul(0)).await;
        }
    }

    #[tokio::test]
    async fn auth_01_masuk_dengan_password_yang_cocok() {
        let kunci = RepositoriKunciMemori::default();

        let akun = Masuk::new(KredensialMemori(aktif()), &kunci)
            .jalankan(&admin(), pukul(0))
            .await;

        assert_eq!(akun.unwrap(), AkunUji { aktif: true });
    }

    #[tokio::test]
    async fn auth_01_menolak_password_salah_dengan_kode_umum() {
        let kunci = RepositoriKunciMemori::default();

        let hasil = Masuk::new(KredensialMemori(None), &kunci)
            .jalankan(&admin(), pukul(0))
            .await;

        assert_eq!(hasil.unwrap_err().kode(), "kredensial_salah");
        assert_eq!(kunci.status(&admin()).gagal(), 1);
    }

    #[tokio::test]
    async fn auth_02_menolak_akun_nonaktif_dengan_kode_yang_sama() {
        let kunci = RepositoriKunciMemori::default();
        let nonaktif = Some(AkunUji { aktif: false });

        let hasil = Masuk::new(KredensialMemori(nonaktif), &kunci)
            .jalankan(&admin(), pukul(0))
            .await;

        assert_eq!(hasil.unwrap_err().kode(), "kredensial_salah");
    }

    #[tokio::test]
    async fn auth_01_mengunci_pada_gagal_kelima() {
        let kunci = RepositoriKunciMemori::default();
        gagal_berulang(&kunci, 4).await;

        let hasil = Masuk::new(KredensialMemori(None), &kunci)
            .jalankan(&admin(), pukul(0))
            .await;

        assert_eq!(hasil.unwrap_err().kode(), "akun_terkunci");
    }

    #[tokio::test]
    async fn auth_01_menolak_password_benar_selama_terkunci() {
        let kunci = RepositoriKunciMemori::default();
        gagal_berulang(&kunci, 5).await;

        let hasil = Masuk::new(KredensialMemori(aktif()), &kunci)
            .jalankan(&admin(), pukul(14 * 60))
            .await;

        assert_eq!(hasil.unwrap_err().kode(), "akun_terkunci");
    }

    #[tokio::test]
    async fn auth_01_masuk_lagi_setelah_kunci_berakhir_dan_hitungan_direset() {
        let kunci = RepositoriKunciMemori::default();
        gagal_berulang(&kunci, 5).await;

        let hasil = Masuk::new(KredensialMemori(aktif()), &kunci)
            .jalankan(&admin(), pukul(15 * 60))
            .await;

        assert!(hasil.is_ok());
        assert_eq!(kunci.status(&admin()), StatusKunci::default());
    }

    fn akun_baru(nama_tampilan: &str) -> AkunBaru {
        AkunBaru {
            username: admin(),
            nama_tampilan: nama_tampilan.to_owned(),
            role: Role::Admin,
        }
    }

    #[tokio::test]
    async fn d_51_membuat_admin_baru() {
        let pengguna = RepositoriPenggunaMemori::default();

        BuatAkun::new(&pengguna)
            .jalankan(&akun_baru("Admin Pusat"), "rahasia-acak-16ch")
            .await
            .unwrap();

        assert_eq!(pengguna.semua(), vec![akun_baru("Admin Pusat")]);
    }

    #[tokio::test]
    async fn d_51_menolak_username_yang_sudah_dipakai() {
        let pengguna = RepositoriPenggunaMemori::default();
        let buat = BuatAkun::new(&pengguna);
        buat.jalankan(&akun_baru("Admin"), "a").await.unwrap();

        let hasil = buat.jalankan(&akun_baru("Admin Lain"), "b").await;

        assert_eq!(hasil.unwrap_err().kode(), "username_sudah_ada");
    }

    #[tokio::test]
    async fn d_51_menolak_nama_tampilan_kosong() {
        let pengguna = RepositoriPenggunaMemori::default();

        let hasil = BuatAkun::new(&pengguna)
            .jalankan(&akun_baru("  "), "a")
            .await;

        assert_eq!(hasil.unwrap_err().kode(), "nama_tampilan_kosong");
    }
}
