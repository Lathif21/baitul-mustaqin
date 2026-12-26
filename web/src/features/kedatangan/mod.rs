//! Kedatangan: scan masuk dan scan keluar dari aplikasi pos (KED-01, KED-02, D-78, D-79), dan
//! koreksi waktunya oleh Admin di web (KED-04, D-85).

pub mod domain;
pub mod infrastructure;
#[cfg(test)]
pub mod memori;
#[cfg(test)]
pub mod memori_beranda;
#[cfg(test)]
pub mod memori_koreksi;
#[cfg(test)]
pub mod memori_penghuni;
pub mod use_cases;
