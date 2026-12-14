//! Domain penitipan: loker putra dan putri, jenis barang yang dititipkan (D-77), penitipan, dan
//! kejadiannya (TTP-04).

mod jenis_barang;
mod kejadian;
mod loker;
mod titipan;

pub use jenis_barang::{
    GagalSatukanJenisBarang, GagalSimpanJenisBarang, RepositoriJenisBarang,
    RepositoriJenisBarangPerangkat, RingkasanJenisBarang,
};
pub use kejadian::{
    JenisKejadian, KETERANGAN_KEJADIAN_MAKS, KejadianBaru, KejadianTercatat, KeteranganKejadian,
    KeteranganTidakSah, PenitipanUntukKejadian, RepositoriKejadianPenitipan,
};
pub use loker::{
    GagalTambahLoker, LokerBaru, RepositoriLoker, RingkasanLoker, kode_loker_berikutnya,
};
pub use titipan::{
    BarangBaru, CaraAmbil, Pengambilan, PengambilanPada, PenitipanBaru, RepositoriPenitipan,
    TitipanKedatangan,
};
