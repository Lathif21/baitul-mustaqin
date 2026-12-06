//! Pindah domisili dan koreksi alamat (SAN-04, D-12, D-62).

use crate::bersama::{GalatPenyimpanan, KodeKesalahan, Tanggal};
use crate::features::akun::domain::CakupanWilayah;
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};
use crate::features::santri::domain::{
    AlamatDomisili, BidangSantri, DomisiliPindahan, DomisiliTerkini, GalatBidang, IsianDomisili,
    RepositoriDomisili, akhir_domisili_lama, rapikan_alamat,
};
use crate::features::wilayah::domain::RepositoriWilayah;

use super::periksa_desa::{HasilPeriksa, kabkota_desa};

#[derive(Debug, thiserror::Error)]
pub enum GagalUbahDomisili {
    /// Santri tidak ada atau di luar cakupan pengguna: keduanya dijawab sama (D-55).
    #[error("santri tidak ditemukan dalam cakupan pengguna")]
    SantriTidakDitemukan,
    /// Semua isian yang salah sekaligus.
    #[error("isian domisili tidak sah: {0:?}")]
    Isian(Vec<GalatBidang>),
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalUbahDomisili {
    fn kode(&self) -> &'static str {
        match self {
            Self::SantriTidakDitemukan => "santri_tidak_ditemukan",
            Self::Isian(_) => "isian_domisili_tidak_sah",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

/// Siapa yang mengubah: konteks untuk log, cakupan untuk santri dan desa yang boleh dipilih.
pub struct Pelaku<'a> {
    pub konteks: &'a KonteksAksi,
    pub cakupan: &'a CakupanWilayah,
}

pub struct IsianPindah {
    pub santri_id: String,
    pub tanggal_pindah: Tanggal,
    pub domisili: IsianDomisili,
}

pub struct IsianKoreksi {
    pub santri_id: String,
    pub domisili: IsianDomisili,
}

#[derive(Debug)]
pub struct HasilPindah {
    /// Domisili baru di luar cakupan pengguna: santri tidak lagi terlihat olehnya (D-62).
    pub is_keluar_wilayah: bool,
}

/// Pindah domisili menambah riwayat; koreksi alamat mengubah domisili terkini. Keduanya
/// tercatat di log (LOG-01) dan dijalankan di dalam satu transaksi database.
pub struct UbahDomisili<W, D, L> {
    wilayah: W,
    domisili: D,
    log: L,
}

impl<W, D, L> UbahDomisili<W, D, L>
where
    W: RepositoriWilayah,
    D: RepositoriDomisili,
    L: PencatatAktivitas,
{
    pub fn new(wilayah: W, domisili: D, log: L) -> Self {
        Self {
            wilayah,
            domisili,
            log,
        }
    }

    /// Desa tujuan bebas (D-62): DPD boleh mencatat santrinya pindah ke kab/kota lain.
    pub async fn pindah(
        &self,
        isian: &IsianPindah,
        pelaku: &Pelaku<'_>,
    ) -> Result<HasilPindah, GagalUbahDomisili> {
        let pindahan = self.periksa_pindah(isian, pelaku).await?;
        let is_keluar_wilayah = !pelaku.cakupan.is_mencakup(&pindahan.baru.kode_kabkota);
        self.domisili.pindah(&pindahan).await?;
        let entri = entri_log(pelaku, Aksi::DomisiliDipindah, &isian.santri_id);
        self.catat(&entri).await?;
        Ok(HasilPindah { is_keluar_wilayah })
    }

    /// Tanggal pindah dan alamat baru diperiksa bersama, agar semua kesalahan tampil sekaligus.
    async fn periksa_pindah(
        &self,
        isian: &IsianPindah,
        pelaku: &Pelaku<'_>,
    ) -> Result<DomisiliPindahan, GagalUbahDomisili> {
        let lama = self.terkini(&isian.santri_id, pelaku.cakupan).await?;
        let hari_ini = Tanggal::wib_pada(pelaku.konteks.waktu);
        let akhir = akhir_domisili_lama(&lama, isian.tanggal_pindah, hari_ini)
            .map_err(|galat| vec![GalatBidang::baru(BidangSantri::TanggalPindah, &galat)]);
        let alamat = self
            .periksa(&isian.domisili, &CakupanWilayah::Semua)
            .await?;
        let (lama_berlaku_sampai, baru) =
            gabung(akhir, alamat).map_err(GagalUbahDomisili::Isian)?;
        Ok(DomisiliPindahan {
            santri_id: isian.santri_id.clone(),
            lama_id: lama.id,
            lama_berlaku_sampai,
            baru,
            berlaku_sejak: isian.tanggal_pindah,
        })
    }

    /// Desa hasil koreksi harus di cakupan pengguna; tanggal berlaku tidak berubah.
    pub async fn koreksi(
        &self,
        isian: &IsianKoreksi,
        pelaku: &Pelaku<'_>,
    ) -> Result<(), GagalUbahDomisili> {
        let terkini = self.terkini(&isian.santri_id, pelaku.cakupan).await?;
        let alamat = self.periksa(&isian.domisili, pelaku.cakupan).await?;
        let alamat = alamat.map_err(GagalUbahDomisili::Isian)?;
        self.domisili.koreksi(&terkini.id, &alamat).await?;
        self.catat(&entri_log(pelaku, Aksi::AlamatDikoreksi, &isian.santri_id))
            .await
    }

    async fn terkini(
        &self,
        santri_id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<DomisiliTerkini, GagalUbahDomisili> {
        let terkini = self.domisili.terkini(santri_id, cakupan).await?;
        terkini.ok_or(GagalUbahDomisili::SantriTidakDitemukan)
    }

    /// RT/RW dan desa diperiksa bersama, agar semua kesalahan tampil sekaligus.
    async fn periksa(
        &self,
        isian: &IsianDomisili,
        cakupan: &CakupanWilayah,
    ) -> HasilPeriksa<AlamatDomisili> {
        let alamat = rapikan_alamat(isian);
        let kabkota = kabkota_desa(&self.wilayah, &isian.kode_desa, cakupan).await?;
        Ok(
            gabung(alamat, kabkota).map(|(alamat, kode_kabkota)| AlamatDomisili {
                kode_desa: isian.kode_desa.clone(),
                kode_kabkota,
                alamat,
            }),
        )
    }

    async fn catat(&self, entri: &EntriLog) -> Result<(), GagalUbahDomisili> {
        Ok(self.log.catat(entri).await?)
    }
}

/// Entri log berisi ID santri saja, tanpa alamat (PRIV-01).
fn entri_log(pelaku: &Pelaku<'_>, aksi: Aksi, santri_id: &str) -> EntriLog {
    EntriLog::baru(pelaku.konteks, aksi, Some(Entitas::santri(santri_id)))
}

/// Dua hasil pemeriksaan menjadi satu; kesalahan keduanya digabung dengan urutan tetap.
fn gabung<A, B>(
    a: Result<A, Vec<GalatBidang>>,
    b: Result<B, Vec<GalatBidang>>,
) -> Result<(A, B), Vec<GalatBidang>> {
    match (a, b) {
        (Ok(a), Ok(b)) => Ok((a, b)),
        (a, b) => Err(a.err().into_iter().chain(b.err()).flatten().collect()),
    }
}

#[cfg(test)]
#[path = "ubah_domisili_tests.rs"]
mod tests;
