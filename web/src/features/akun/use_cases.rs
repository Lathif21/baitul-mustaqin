//! Use case akun: login (AUTH-01), kelola akun oleh Admin (AUTH-02), dan perangkat pos (AUTH-05).

mod buat_akun;
mod cakupan;
mod kelola_akun;
mod masuk;
mod perangkat;

pub use buat_akun::{BuatAkun, DataAkunBaru, GagalBuatAkun, JenisAkun};
pub use cakupan::{GagalTentukanCakupan, TentukanCakupan};
pub use kelola_akun::{GagalKelolaAkun, KelolaAkun, UbahAkun};
pub use masuk::{GagalMasuk, Masuk};
pub use perangkat::{
    GagalKelolaPerangkat, KelolaPerangkat, KenaliPerangkat, LihatPerangkat, PerangkatTerdaftar,
    PortKelolaPerangkat,
};
