//! Admin atau DPD wilayahnya melengkapi NIK santri yang belum punya NIK (NIK-03, OP-04, D-74).
//! NIK dicek NIK-01 (bagian tanggal lahir yang tidak diketahui dilewati) dan NIK-02; persetujuan
//! UU PDP wajib bila santri belum punya. Dijalankan di dalam satu transaksi bersama lognya.

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};
use crate::features::akun::domain::CakupanWilayah;
use crate::features::log::domain::{Aksi, Entitas, EntriLog, PencatatAktivitas};
use crate::features::nik::domain::{Nik, RepositoriPemilikNik};
use crate::features::nik::use_cases::{GagalValidasiNik, IsianNik, ValidasiNik};
use crate::features::santri::domain::{
    BidangSantri, GagalSimpanSantri, GalatBidang, NikDilengkapi, Persetujuan,
    RepositoriLengkapiNik, SantriUntukNik,
};
use crate::features::wilayah::domain::RepositoriWilayah;

use super::Pelaku;
use super::galat_nik::{galat_nik, galat_nik_dipakai, pemilik_terlihat};

const PERSETUJUAN_WAJIB: GalatBidang =
    GalatBidang::kode(BidangSantri::Persetujuan, "persetujuan_wajib");

#[derive(Debug, thiserror::Error)]
pub enum GagalLengkapiNik {
    /// Tidak ada, atau di luar cakupan pengguna (D-55).
    #[error("santri tidak ditemukan")]
    SantriTidakDitemukan,
    /// Mengubah NIK yang sudah ada bukan bagian pelengkapan.
    #[error("santri sudah punya NIK")]
    SudahBerNik,
    /// `pemilik_nik` seperti pendaftaran: hanya bila pengguna berhak melihatnya (NIK-02).
    #[error("isian NIK tidak sah: {galat:?}")]
    Isian {
        galat: Vec<GalatBidang>,
        pemilik_nik: Option<String>,
    },
    #[error("pencatat persetujuan tidak dikenal")]
    TanpaPencatat,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalLengkapiNik {
    fn kode(&self) -> &'static str {
        match self {
            Self::SantriTidakDitemukan => "santri_tidak_ditemukan",
            Self::SudahBerNik => "santri_sudah_ber_nik",
            Self::Isian { .. } => "isian_tidak_sah",
            Self::TanpaPencatat => "tanpa_pencatat",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

/// Data formulir: santri itu bila ada dalam cakupan pengguna (D-55).
pub struct LihatSantriUntukNik<R> {
    santri: R,
}

impl<R: RepositoriLengkapiNik> LihatSantriUntukNik<R> {
    pub fn new(santri: R) -> Self {
        Self { santri }
    }

    pub async fn jalankan(
        &self,
        id: &str,
        cakupan: &CakupanWilayah,
    ) -> Result<Option<SantriUntukNik>, GalatPenyimpanan> {
        self.santri.untuk_nik(id, cakupan).await
    }
}

pub struct IsianLengkapiNik {
    pub santri_id: String,
    pub nik: String,
    pub is_setuju: bool,
}

pub struct PortLengkapiNik<R, W, P, L> {
    pub santri: R,
    pub validasi_nik: ValidasiNik<W, P>,
    pub log: L,
}

pub struct LengkapiNik<R, W, P, L> {
    port: PortLengkapiNik<R, W, P, L>,
}

impl<R, W, P, L> LengkapiNik<R, W, P, L>
where
    R: RepositoriLengkapiNik,
    W: RepositoriWilayah,
    P: RepositoriPemilikNik,
    L: PencatatAktivitas,
{
    pub fn new(port: PortLengkapiNik<R, W, P, L>) -> Self {
        Self { port }
    }

    pub async fn jalankan(
        &self,
        isian: &IsianLengkapiNik,
        pelaku: &Pelaku<'_>,
    ) -> Result<(), GagalLengkapiNik> {
        let santri = self.santri_tanpa_nik(&isian.santri_id, pelaku).await?;
        let persetujuan = persetujuan_untuk(&santri, isian, pelaku)?;
        let isian_nik = isian_nik(&santri, isian);
        let nik = self.periksa_nik(&isian_nik, pelaku).await?;
        let dilengkapi = NikDilengkapi {
            santri_id: isian.santri_id.clone(),
            nik,
            persetujuan,
        };
        self.simpan(&dilengkapi).await?;
        let entitas = Some(Entitas::santri(&isian.santri_id));
        let entri = EntriLog::baru(pelaku.konteks, Aksi::NikDilengkapi, entitas);
        Ok(self.port.log.catat(&entri).await?)
    }

    async fn santri_tanpa_nik(
        &self,
        id: &str,
        pelaku: &Pelaku<'_>,
    ) -> Result<SantriUntukNik, GagalLengkapiNik> {
        let santri = self.port.santri.untuk_nik(id, pelaku.cakupan).await?;
        let santri = santri.ok_or(GagalLengkapiNik::SantriTidakDitemukan)?;
        if santri.is_ber_nik {
            return Err(GagalLengkapiNik::SudahBerNik);
        }
        Ok(santri)
    }

    async fn periksa_nik(
        &self,
        isian_nik: &IsianNik,
        pelaku: &Pelaku<'_>,
    ) -> Result<Nik, GagalLengkapiNik> {
        let validasi = &self.port.validasi_nik;
        match validasi.jalankan(isian_nik, pelaku.cakupan).await {
            Ok(nik) => Ok(nik),
            Err(GagalValidasiNik::Penyimpanan(galat)) => Err(galat.into()),
            Err(galat) => Err(GagalLengkapiNik::Isian {
                galat: galat_nik(&galat),
                pemilik_nik: pemilik_terlihat(galat),
            }),
        }
    }

    /// NIK yang bentrok di indeks unik (dua pengisian bersamaan) menjadi galat isian; santri yang
    /// NIK-nya terisi lebih dulu menjadi "sudah ber-NIK".
    async fn simpan(&self, dilengkapi: &NikDilengkapi) -> Result<(), GagalLengkapiNik> {
        match self.port.santri.simpan_nik(dilengkapi).await {
            Ok(true) => Ok(()),
            Ok(false) => Err(GagalLengkapiNik::SudahBerNik),
            Err(GagalSimpanSantri::NikSudahDipakai) => Err(GagalLengkapiNik::Isian {
                galat: vec![galat_nik_dipakai()],
                pemilik_nik: None,
            }),
            Err(GagalSimpanSantri::Penyimpanan(galat)) => Err(galat.into()),
        }
    }
}

/// NIK milik santri itu sendiri tidak dianggap sudah dipakai.
fn isian_nik(santri: &SantriUntukNik, isian: &IsianLengkapiNik) -> IsianNik {
    IsianNik {
        nik: isian.nik.clone(),
        pembanding: santri.pembanding(),
        santri_id: Some(isian.santri_id.clone()),
    }
}

/// Persetujuan dicatat atas nama pengguna yang login (OP-04); santri yang sudah punya tidak
/// dicatat ulang.
fn persetujuan_untuk(
    santri: &SantriUntukNik,
    isian: &IsianLengkapiNik,
    pelaku: &Pelaku<'_>,
) -> Result<Option<Persetujuan>, GagalLengkapiNik> {
    if santri.is_ada_persetujuan {
        return Ok(None);
    }
    if !isian.is_setuju {
        return Err(GagalLengkapiNik::Isian {
            galat: vec![PERSETUJUAN_WAJIB],
            pemilik_nik: None,
        });
    }
    let oleh = pelaku.konteks.pengguna_id.clone();
    Ok(Some(Persetujuan {
        oleh: oleh.ok_or(GagalLengkapiNik::TanpaPencatat)?,
        waktu: pelaku.konteks.waktu,
    }))
}

#[cfg(test)]
#[path = "lengkapi_nik_tests.rs"]
mod tests;
