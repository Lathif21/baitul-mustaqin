//! Port akun di memori untuk tes unit use case.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;

use super::domain::{
    AkunBaru, AkunMasuk, GagalSimpanPengguna, GagalUbahAkun, PasswordBaru, PemeriksaKredensial,
    RepositoriKunci, RepositoriPengguna, RingkasanAkun, Role, StatusKunci, Username,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AkunUji {
    pub id: String,
    pub aktif: bool,
}

impl AkunUji {
    pub fn aktif(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            aktif: true,
        }
    }
}

impl AkunMasuk for AkunUji {
    fn id(&self) -> String {
        self.id.clone()
    }

    fn is_aktif(&self) -> bool {
        self.aktif
    }
}

/// Hasil pemeriksaan password yang sudah ditentukan tes.
pub struct KredensialMemori {
    akun: Option<AkunUji>,
    id_terdaftar: Option<String>,
}

impl KredensialMemori {
    /// Password cocok untuk akun ini.
    pub fn terdaftar(akun: AkunUji) -> Self {
        let id_terdaftar = Some(akun.id.clone());
        Self {
            akun: Some(akun),
            id_terdaftar,
        }
    }

    /// Password salah; `id_terdaftar` kosong berarti username-nya tidak ada.
    pub fn password_salah(id_terdaftar: Option<&str>) -> Self {
        Self {
            akun: None,
            id_terdaftar: id_terdaftar.map(str::to_owned),
        }
    }
}

impl PemeriksaKredensial for KredensialMemori {
    type Akun = AkunUji;

    async fn periksa(&self, _username: &Username) -> Result<Option<AkunUji>, GalatPenyimpanan> {
        Ok(self.akun.clone())
    }

    async fn cari_id(&self, _username: &Username) -> Result<Option<String>, GalatPenyimpanan> {
        Ok(self.id_terdaftar.clone())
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

struct AkunTersimpan {
    id: String,
    akun: AkunBaru,
    aktif: bool,
    password: String,
}

#[derive(Default)]
pub struct RepositoriPenggunaMemori {
    akun: Mutex<Vec<AkunTersimpan>>,
}

impl RepositoriPenggunaMemori {
    pub fn semua(&self) -> Vec<AkunBaru> {
        let semua = self.akun.lock().unwrap();
        semua
            .iter()
            .map(|tersimpan| tersimpan.akun.clone())
            .collect()
    }

    pub fn id_dari(&self, username: &str) -> String {
        self.cari(
            |tersimpan| tersimpan.akun.username.nilai() == username,
            |t| t.id.clone(),
        )
    }

    pub fn is_aktif(&self, id: &str) -> bool {
        self.cari(|tersimpan| tersimpan.id == id, |tersimpan| tersimpan.aktif)
    }

    pub fn password(&self, id: &str) -> String {
        self.cari(|tersimpan| tersimpan.id == id, |t| t.password.clone())
    }

    fn cari<T>(
        &self,
        cocok: impl Fn(&AkunTersimpan) -> bool,
        ambil: impl Fn(&AkunTersimpan) -> T,
    ) -> T {
        let semua = self.akun.lock().unwrap();
        ambil(semua.iter().find(|tersimpan| cocok(tersimpan)).unwrap())
    }

    fn ubah(&self, id: &str, ubah: impl FnOnce(&mut AkunTersimpan)) -> Result<(), GagalUbahAkun> {
        let mut semua = self.akun.lock().unwrap();
        let tersimpan = semua.iter_mut().find(|tersimpan| tersimpan.id == id);
        ubah(tersimpan.ok_or(GagalUbahAkun::TidakDitemukan)?);
        Ok(())
    }

    fn jumlah_admin_aktif(&self) -> usize {
        let semua = self.akun.lock().unwrap();
        semua
            .iter()
            .filter(|tersimpan| tersimpan.aktif && tersimpan.akun.role == Role::Admin)
            .count()
    }

    fn is_admin_aktif(&self, id: &str) -> bool {
        let semua = self.akun.lock().unwrap();
        semua
            .iter()
            .any(|t| t.id == id && t.aktif && t.akun.role == Role::Admin)
    }
}

impl RepositoriPengguna for &RepositoriPenggunaMemori {
    async fn buat(
        &self,
        akun: &AkunBaru,
        password: &PasswordBaru,
    ) -> Result<String, GagalSimpanPengguna> {
        let mut semua = self.akun.lock().unwrap();
        if semua.iter().any(|ada| ada.akun.username == akun.username) {
            return Err(GagalSimpanPengguna::UsernameSudahAda);
        }
        let id = format!("akun-{}", semua.len() + 1);
        let password = password.nilai().to_owned();
        semua.push(AkunTersimpan {
            id: id.clone(),
            akun: akun.clone(),
            aktif: true,
            password,
        });
        Ok(id)
    }

    async fn temukan(&self, id: &str) -> Result<Option<RingkasanAkun>, GalatPenyimpanan> {
        let semua = self.akun.lock().unwrap();
        Ok(semua
            .iter()
            .find(|tersimpan| tersimpan.id == id)
            .map(ringkas))
    }

    async fn daftar(&self) -> Result<Vec<RingkasanAkun>, GalatPenyimpanan> {
        let semua = self.akun.lock().unwrap();
        Ok(semua.iter().map(ringkas).collect())
    }

    async fn nonaktifkan(&self, id: &str) -> Result<(), GagalUbahAkun> {
        if self.is_admin_aktif(id) && self.jumlah_admin_aktif() == 1 {
            return Err(GagalUbahAkun::AdminAktifTerakhir);
        }
        self.ubah(id, |tersimpan| tersimpan.aktif = false)
    }

    async fn aktifkan(&self, id: &str) -> Result<(), GagalUbahAkun> {
        self.ubah(id, |tersimpan| tersimpan.aktif = true)
    }

    async fn ganti_password(&self, id: &str, password: &PasswordBaru) -> Result<(), GagalUbahAkun> {
        let password = password.nilai().to_owned();
        self.ubah(id, |tersimpan| tersimpan.password = password)
    }
}

fn ringkas(tersimpan: &AkunTersimpan) -> RingkasanAkun {
    RingkasanAkun {
        id: tersimpan.id.clone(),
        username: tersimpan.akun.username.nilai().to_owned(),
        nama_tampilan: tersimpan.akun.nama_tampilan.clone(),
        role: tersimpan.akun.role.nama().to_owned(),
        nama_dpd: tersimpan.akun.role.dpd_id().map(str::to_owned),
        aktif: tersimpan.aktif,
    }
}
