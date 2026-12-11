//! Santri: pendaftaran dengan domisili dan foto (SAN-01, FOTO-01/02), nomor santri (SAN-02),
//! pencarian (SAN-03), dan pindah domisili atau koreksi alamat (SAN-04).

pub mod domain;
pub mod infrastructure;
#[cfg(test)]
pub mod memori;
#[cfg(test)]
pub mod memori_domisili;
#[cfg(test)]
pub mod memori_kedatangan;
pub mod use_cases;
