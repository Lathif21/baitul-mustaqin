//! Penitipan: master loker dan jenis barang (TTP-05, D-77); penitipan barang menyusul lewat
//! aplikasi pos (TTP-01 s.d. TTP-04).

pub mod domain;
pub mod infrastructure;
#[cfg(test)]
pub mod memori;
pub mod use_cases;
