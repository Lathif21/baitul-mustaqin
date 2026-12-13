//! Domain penitipan: loker putra dan putri, serta jenis barang yang dititipkan (D-77).

mod jenis_barang;
mod loker;
mod titipan;

pub use jenis_barang::{
    GagalSatukanJenisBarang, GagalSimpanJenisBarang, RepositoriJenisBarang,
    RepositoriJenisBarangPerangkat, RingkasanJenisBarang,
};
pub use loker::{
    GagalTambahLoker, LokerBaru, RepositoriLoker, RingkasanLoker, kode_loker_berikutnya,
};
pub use titipan::{
    BarangBaru, CaraAmbil, Pengambilan, PengambilanPada, PenitipanBaru, RepositoriPenitipan,
    TitipanKedatangan,
};
