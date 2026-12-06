use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::akun::domain::{
    GagalUbahAkun, PasswordBaru, RepositoriPengguna, RingkasanAkun,
};

#[derive(Debug, thiserror::Error)]
pub enum GagalKelolaAkun {
    #[error("akun tidak ditemukan")]
    TidakDitemukan,
    #[error("Admin tidak bisa menonaktifkan akunnya sendiri")]
    NonaktifkanDiriSendiri,
    #[error("Admin aktif terakhir tidak bisa dinonaktifkan")]
    AdminAktifTerakhir,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalKelolaAkun {
    fn kode(&self) -> &'static str {
        match self {
            Self::TidakDitemukan => "akun_tidak_ditemukan",
            Self::NonaktifkanDiriSendiri => "nonaktifkan_diri_sendiri",
            Self::AdminAktifTerakhir => "admin_aktif_terakhir",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

impl From<GagalUbahAkun> for GagalKelolaAkun {
    fn from(galat: GagalUbahAkun) -> Self {
        match galat {
            GagalUbahAkun::TidakDitemukan => Self::TidakDitemukan,
            GagalUbahAkun::AdminAktifTerakhir => Self::AdminAktifTerakhir,
            GagalUbahAkun::Penyimpanan(galat) => Self::Penyimpanan(galat),
        }
    }
}

/// Admin melihat, menonaktifkan, mengaktifkan, dan mereset password akun (AUTH-02). Setelah
/// reset, pengguna tidak wajib mengganti password (D-51).
pub struct KelolaAkun<P> {
    pengguna: P,
}

impl<P: RepositoriPengguna> KelolaAkun<P> {
    pub fn new(pengguna: P) -> Self {
        Self { pengguna }
    }

    pub async fn temukan(&self, id: &str) -> Result<RingkasanAkun, GagalKelolaAkun> {
        let akun = self.pengguna.temukan(id).await?;
        akun.ok_or(GagalKelolaAkun::TidakDitemukan)
    }

    pub async fn daftar(&self) -> Result<Vec<RingkasanAkun>, GalatPenyimpanan> {
        self.pengguna.daftar().await
    }

    /// `pelaku_id` adalah Admin yang sedang login.
    pub async fn nonaktifkan(&self, pelaku_id: &str, id: &str) -> Result<(), GagalKelolaAkun> {
        if pelaku_id == id {
            return Err(GagalKelolaAkun::NonaktifkanDiriSendiri);
        }
        Ok(self.pengguna.nonaktifkan(id).await?)
    }

    pub async fn aktifkan(&self, id: &str) -> Result<(), GagalKelolaAkun> {
        Ok(self.pengguna.aktifkan(id).await?)
    }

    pub async fn reset_password(
        &self,
        id: &str,
        password: &PasswordBaru,
    ) -> Result<(), GagalKelolaAkun> {
        Ok(self.pengguna.ganti_password(id, password).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::akun::domain::{AkunBaru, Role, Username};
    use crate::features::akun::memori::RepositoriPenggunaMemori;

    async fn akun(pengguna: &RepositoriPenggunaMemori, username: &str, role: Role) -> String {
        let akun = AkunBaru {
            username: Username::dari(username).unwrap(),
            nama_tampilan: username.to_owned(),
            role,
        };
        let password = PasswordBaru::dari("password-sintetis").unwrap();
        (&pengguna).buat(&akun, &password).await.unwrap();
        pengguna.id_dari(username)
    }

    fn dpd() -> Role {
        Role::Dpd {
            dpd_id: "dpd-1".to_owned(),
        }
    }

    #[tokio::test]
    async fn auth_02_menonaktifkan_lalu_mengaktifkan_akun_dpd() {
        let pengguna = RepositoriPenggunaMemori::default();
        let admin = akun(&pengguna, "admin", Role::Admin).await;
        let dpd = akun(&pengguna, "dpd-malang", dpd()).await;
        let kelola = KelolaAkun::new(&pengguna);

        kelola.nonaktifkan(&admin, &dpd).await.unwrap();
        assert!(!pengguna.is_aktif(&dpd));

        kelola.aktifkan(&dpd).await.unwrap();
        assert!(pengguna.is_aktif(&dpd));
    }

    #[tokio::test]
    async fn auth_02_admin_tidak_bisa_menonaktifkan_dirinya_sendiri() {
        let pengguna = RepositoriPenggunaMemori::default();
        let admin = akun(&pengguna, "admin", Role::Admin).await;

        let hasil = KelolaAkun::new(&pengguna).nonaktifkan(&admin, &admin).await;

        assert_eq!(hasil.unwrap_err().kode(), "nonaktifkan_diri_sendiri");
    }

    #[tokio::test]
    async fn auth_02_admin_aktif_terakhir_tidak_bisa_dinonaktifkan() {
        let pengguna = RepositoriPenggunaMemori::default();
        let admin = akun(&pengguna, "admin", Role::Admin).await;
        let kedua = akun(&pengguna, "admin-2", Role::Admin).await;
        let kelola = KelolaAkun::new(&pengguna);
        kelola.nonaktifkan(&admin, &kedua).await.unwrap();

        let hasil = kelola.nonaktifkan("akun-lain", &admin).await;

        assert_eq!(hasil.unwrap_err().kode(), "admin_aktif_terakhir");
    }

    #[tokio::test]
    async fn auth_02_mereset_password_akun() {
        let pengguna = RepositoriPenggunaMemori::default();
        let dpd = akun(&pengguna, "dpd-malang", dpd()).await;
        let baru = PasswordBaru::dari("password-baru-1").unwrap();

        KelolaAkun::new(&pengguna)
            .reset_password(&dpd, &baru)
            .await
            .unwrap();

        assert_eq!(pengguna.password(&dpd), "password-baru-1");
    }

    #[tokio::test]
    async fn auth_02_menolak_akun_yang_tidak_ada() {
        let pengguna = RepositoriPenggunaMemori::default();

        let hasil = KelolaAkun::new(&pengguna).aktifkan("tidak-ada").await;

        assert_eq!(hasil.unwrap_err().kode(), "akun_tidak_ditemukan");
    }
}
