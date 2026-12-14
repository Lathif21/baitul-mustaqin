//! Sinkronisasi aplikasi pos (OFF-02, OFF-03, D-78): tarik data dengan cursor `updated_at` dan
//! terima aksi perangkat dengan idempotensi.

pub mod domain;
pub mod infrastructure;
#[cfg(test)]
pub mod memori;
#[cfg(test)]
pub mod memori_tinjauan;
pub mod use_cases;
