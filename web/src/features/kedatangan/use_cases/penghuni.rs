//! Riwayat penghuni kamar (KMR-02, D-87) untuk Admin.

use crate::features::kamar::domain::{GagalSimpanKamar, RepositoriKamar, RingkasanKamar};
use crate::features::kedatangan::domain::{
    PenghuniKamar, PilihanRiwayat, PilihanTidakSah, RepositoriPenghuniKamar,
};

/// Kamar beserta penghuninya, atau alasan pilihan waktu tidak bisa dipakai.
#[derive(Debug)]
pub struct RiwayatKamar {
    pub kamar: RingkasanKamar,
    pub penghuni: Result<Vec<PenghuniKamar>, PilihanTidakSah>,
}

pub struct LihatRiwayatKamar<K, P> {
    kamar: K,
    penghuni: P,
}

impl<K: RepositoriKamar, P: RepositoriPenghuniKamar> LihatRiwayatKamar<K, P> {
    pub fn new(kamar: K, penghuni: P) -> Self {
        Self { kamar, penghuni }
    }

    /// Pilihan yang tak terbaca atau tidak sah tetap menampilkan kamarnya, tanpa penghuni.
    pub async fn jalankan(
        &self,
        kamar_id: &str,
        pilihan: Result<PilihanRiwayat, PilihanTidakSah>,
    ) -> Result<RiwayatKamar, GagalSimpanKamar> {
        let kamar = self.kamar.temukan(kamar_id).await?;
        let kamar = kamar.ok_or(GagalSimpanKamar::TidakDitemukan)?;
        let penghuni = match pilihan.and_then(PilihanRiwayat::rentang) {
            Ok(rentang) => Ok(self.penghuni.penghuni(&kamar.id, &rentang).await?),
            Err(alasan) => Err(alasan),
        };
        Ok(RiwayatKamar { kamar, penghuni })
    }
}

#[cfg(test)]
#[path = "penghuni_tests.rs"]
mod tests;
