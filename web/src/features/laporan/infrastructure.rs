//! Adaptor laporan: query PostgreSQL dan penulis `.xlsx`.

mod baca;
mod daerah;
mod penitipan;
mod pusat;
mod xlsx;

pub use daerah::RepositoriLaporanDaerahDatabase;
pub use penitipan::RepositoriLaporanPenitipanDatabase;
pub use pusat::RepositoriLaporanPusatDatabase;
pub use xlsx::tulis_xlsx;
