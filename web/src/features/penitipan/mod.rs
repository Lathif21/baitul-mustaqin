//! Penitipan: master loker dan jenis barang (TTP-05, D-77), penitipan barang lewat aplikasi pos
//! (TTP-01, TTP-03), dan kejadian penitipan yang dicatat Admin di web (TTP-04, D-85).

pub mod domain;
pub mod infrastructure;
#[cfg(test)]
pub mod memori;
#[cfg(test)]
pub mod memori_kejadian;
pub mod use_cases;
