//! Domain sinkronisasi: cursor tarik data, tabel yang ditarik, dan aksi perangkat.

mod aksi;
mod cursor;
mod tarik;

pub use aksi::{
    AksiPerangkat, BATAS_KIRIMAN, HasilAksi, IsiAksi, JenisBarangBaru, PemeriksaPengguna,
    PenanganJenisBarang, Penolakan, RepositoriAksi,
};
pub use cursor::{Cursor, CursorTidakSah};
pub use tarik::{
    BATAS_HALAMAN, BarisTarik, HalamanTarik, JEDA_CURSOR, PermintaanTarik, SantriTunggal,
    SumberTarik, TabelTarik,
};
