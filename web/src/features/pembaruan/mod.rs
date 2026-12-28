//! Pembaruan aplikasi pos (OP-14, OP-15, D-98): server menyajikan rilis terbaru dan installernya
//! hanya kepada perangkat bertoken.

pub mod domain;
pub mod infrastructure;
#[cfg(test)]
pub mod memori;
pub mod use_cases;
