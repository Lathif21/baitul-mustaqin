//! Laporan Excel (LAP-01 s.d. LAP-04): Laporan Pusat, Laporan Daerah, Laporan Penitipan, dan
//! Riwayat Kamar. Setiap ekspor tercatat di log tanpa nama (PRIV-01).

pub mod domain;
pub mod infrastructure;
#[cfg(test)]
pub mod memori;
pub mod use_cases;
