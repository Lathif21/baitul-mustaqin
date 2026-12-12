//! Domain penitipan: loker putra dan putri, serta jenis barang yang dititipkan (D-77).

mod jenis_barang;
mod loker;

pub use jenis_barang::{GagalSimpanJenisBarang, RepositoriJenisBarang, RingkasanJenisBarang};
pub use loker::{
    GagalTambahLoker, LokerBaru, RepositoriLoker, RingkasanLoker, kode_loker_berikutnya,
};
