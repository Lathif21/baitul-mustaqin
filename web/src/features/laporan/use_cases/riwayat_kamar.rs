//! Ekspor Riwayat Kamar (LAP-04, D-87, D-88), hanya Admin.

use crate::features::kamar::domain::RepositoriKamar;
use crate::features::kedatangan::domain::{
    PilihanRiwayat, PilihanTidakSah, RepositoriPenghuniKamar,
};
use crate::features::kedatangan::use_cases::LihatRiwayatKamar;
use crate::features::laporan::domain::{Buku, buku_riwayat_kamar};
use crate::features::log::domain::{KonteksAksi, PencatatAktivitas};

use super::GagalEkspor;
use super::catat::catat_ekspor;

pub struct EksporRiwayatKamar<K, P, L> {
    lihat: LihatRiwayatKamar<K, P>,
    log: L,
    konteks: KonteksAksi,
}

/// Pilihan yang sudah dibaca dari layar, dan labelnya untuk nama file dan log.
pub struct PermintaanRiwayatKamar<'a> {
    pub kamar_id: &'a str,
    pub pilihan: Result<PilihanRiwayat, PilihanTidakSah>,
    pub label: &'a str,
}

impl<K: RepositoriKamar, P: RepositoriPenghuniKamar, L: PencatatAktivitas>
    EksporRiwayatKamar<K, P, L>
{
    pub fn new(lihat: LihatRiwayatKamar<K, P>, log: L, konteks: KonteksAksi) -> Self {
        Self {
            lihat,
            log,
            konteks,
        }
    }

    pub async fn jalankan(
        &self,
        permintaan: PermintaanRiwayatKamar<'_>,
    ) -> Result<Buku, GagalEkspor> {
        let kamar_id = permintaan.kamar_id;
        let riwayat = self.lihat.jalankan(kamar_id, permintaan.pilihan).await?;
        let penghuni = riwayat.penghuni?;
        let alasan = format!("riwayat_kamar kamar={kamar_id} {}", permintaan.label);
        catat_ekspor(&self.log, &self.konteks, &alasan).await?;
        Ok(buku_riwayat_kamar(
            &riwayat.kamar.nomor,
            permintaan.label,
            &penghuni,
        ))
    }
}

#[cfg(test)]
#[path = "riwayat_kamar_tests.rs"]
mod tests;
