//! Loker, jenis barang, dan penitipan di PostgreSQL (D-77, D-79).

mod jenis_barang;
mod loker;
mod titipan;

pub use jenis_barang::RepositoriJenisBarangDatabase;
pub use loker::RepositoriLokerDatabase;
pub use titipan::RepositoriPenitipanDatabase;
