//! Port akun di memori untuk tes unit use case.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;

use super::domain::{
    AkunBaru, AkunMasuk, GagalSimpanPengguna, PemeriksaKredensial, RepositoriKunci,
    RepositoriPengguna, StatusKunci, Username,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AkunUji {
    pub aktif: bool,
}

impl AkunMasuk for AkunUji {
    fn is_aktif(&self) -> bool {
        self.aktif
    }
}

/// Hasil pemeriksaan password yang sudah ditentukan tes: `None` berarti username atau password
/// salah.
pub struct KredensialMemori(pub Option<AkunUji>);

impl PemeriksaKredensial for KredensialMemori {
    type Akun = AkunUji;

    async fn periksa(&self, _username: &Username) -> Result<Option<AkunUji>, GalatPenyimpanan> {
        Ok(self.0.clone())
    }
}

#[derive(Default)]
pub struct RepositoriKunciMemori {
    status: Mutex<HashMap<Username, StatusKunci>>,
}

impl RepositoriKunciMemori {
    pub fn status(&self, username: &Username) -> StatusKunci {
        self.status
            .lock()
            .unwrap()
            .get(username)
            .copied()
            .unwrap_or_default()
    }
}

impl RepositoriKunci for &RepositoriKunciMemori {
    async fn baca(&self, username: &Username) -> Result<StatusKunci, GalatPenyimpanan> {
        Ok(self.status(username))
    }

    async fn simpan(
        &self,
        username: &Username,
        status: StatusKunci,
    ) -> Result<(), GalatPenyimpanan> {
        self.status.lock().unwrap().insert(username.clone(), status);
        Ok(())
    }
}

#[derive(Default)]
pub struct RepositoriPenggunaMemori {
    akun: Mutex<Vec<AkunBaru>>,
}

impl RepositoriPenggunaMemori {
    pub fn semua(&self) -> Vec<AkunBaru> {
        self.akun.lock().unwrap().clone()
    }
}

impl RepositoriPengguna for &RepositoriPenggunaMemori {
    async fn buat(&self, akun: &AkunBaru, _password: &str) -> Result<(), GagalSimpanPengguna> {
        let mut semua = self.akun.lock().unwrap();
        if semua.iter().any(|ada| ada.username == akun.username) {
            return Err(GagalSimpanPengguna::UsernameSudahAda);
        }
        semua.push(akun.clone());
        Ok(())
    }
}
