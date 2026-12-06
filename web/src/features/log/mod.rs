//! Log aktivitas: pencatatan tanpa data pribadi dan penghapusan setelah 6 bulan (LOG-01 s.d.
//! LOG-04).

pub mod domain;
pub mod infrastructure;
#[cfg(test)]
pub mod memori;
pub mod use_cases;
