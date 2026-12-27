//! Adaptor tanda terima: salinan lokal SQLite dan printer struk yang dibagikan di Windows.

mod baca;
pub mod escpos;
mod printer;

pub use baca::SumberTandaTerimaSqlite;
pub use printer::PrinterBerbagi;

#[cfg(test)]
mod baca_tests;
