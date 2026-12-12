//! Penerbitan izin oleh DPD atau Admin (IZN-01, NIK-03, D-20, D-21).

use crate::bersama::{GalatPenyimpanan, KodeKesalahan, Tanggal};
use crate::features::akun::domain::CakupanWilayah;
use crate::features::izin::domain::{
    IzinBaru, IzinDitolak, KeadaanKedatangan, KondisiPenerbitan, Pembaca, PortKedatangan,
    RepositoriIzin, SantriIzin, kedaluwarsa_untuk, periksa_penerbitan, peringatan_jeda,
};
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};

/// Siapa yang bertindak: konteks untuk log, cakupan untuk santri dan izin yang boleh disentuh.
pub struct Pelaku<'a> {
    pub konteks: &'a KonteksAksi,
    pub cakupan: &'a CakupanWilayah,
}

impl Pelaku<'_> {
    /// Cakupan pelaku, dengan status izin dihitung pada waktu aksinya.
    pub fn pembaca(&self) -> Pembaca<'_> {
        Pembaca {
            cakupan: self.cakupan,
            sekarang: self.konteks.waktu,
        }
    }
}

/// Formulir penerbitan: santri, alasan penolakan bila ada, dan peringatan jeda (D-20).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PenerbitanSiap {
    pub santri: SantriIzin,
    pub penolakan: Option<IzinDitolak>,
    /// Tanggal paling awal boleh masuk bila jeda belum terpenuhi hari ini.
    pub boleh_masuk: Option<Tanggal>,
}

#[derive(Debug, thiserror::Error)]
pub enum GagalTerbitkanIzin {
    #[error("santri tidak ditemukan")]
    SantriTidakDitemukan,
    #[error(transparent)]
    Ditolak(#[from] IzinDitolak),
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalTerbitkanIzin {
    fn kode(&self) -> &'static str {
        match self {
            Self::SantriTidakDitemukan => "santri_tidak_ditemukan",
            Self::Ditolak(galat) => galat.kode(),
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

fn kondisi(santri: &SantriIzin, kedatangan: KeadaanKedatangan) -> KondisiPenerbitan {
    KondisiPenerbitan {
        is_di_pondok: kedatangan.is_di_pondok,
        is_ada_izin_aktif: santri.izin_aktif.is_some(),
        is_nik_valid: santri.is_nik_valid,
        dpd_id: santri.dpd_id.clone(),
    }
}

/// Isi formulir penerbitan; `None` bila santri tidak ada atau di luar cakupan (404, D-55).
pub struct SiapkanPenerbitan<R, K> {
    izin: R,
    kedatangan: K,
}

impl<R: RepositoriIzin, K: PortKedatangan> SiapkanPenerbitan<R, K> {
    pub fn new(izin: R, kedatangan: K) -> Self {
        Self { izin, kedatangan }
    }

    pub async fn jalankan(
        &self,
        santri_id: &str,
        pembaca: &Pembaca<'_>,
    ) -> Result<Option<PenerbitanSiap>, GalatPenyimpanan> {
        let Some(santri) = self.izin.santri(santri_id, pembaca).await? else {
            return Ok(None);
        };
        let kedatangan = self.kedatangan.keadaan(santri_id).await?;
        let keluar = kedatangan.keluar_terakhir.map(Tanggal::wib_pada);
        Ok(Some(PenerbitanSiap {
            penolakan: periksa_penerbitan(&kondisi(&santri, kedatangan)).err(),
            boleh_masuk: peringatan_jeda(keluar, Tanggal::wib_pada(pembaca.sekarang)),
            santri,
        }))
    }
}

/// Menerbitkan izin bersama lognya; dijalankan di dalam satu transaksi database.
pub struct TerbitkanIzin<R, K, L> {
    izin: R,
    kedatangan: K,
    log: L,
}

impl<R: RepositoriIzin, K: PortKedatangan, L: PencatatAktivitas> TerbitkanIzin<R, K, L> {
    pub fn new(izin: R, kedatangan: K, log: L) -> Self {
        Self {
            izin,
            kedatangan,
            log,
        }
    }

    /// Mengembalikan ID izin baru.
    pub async fn jalankan(
        &self,
        santri_id: &str,
        pelaku: &Pelaku<'_>,
    ) -> Result<String, GagalTerbitkanIzin> {
        let santri = self.izin.santri(santri_id, &pelaku.pembaca()).await?;
        let santri = santri.ok_or(GagalTerbitkanIzin::SantriTidakDitemukan)?;
        let kedatangan = self.kedatangan.keadaan(santri_id).await?;
        let dpd_id = periksa_penerbitan(&kondisi(&santri, kedatangan))?;
        let id = self
            .izin
            .simpan(&izin_baru(santri.id, dpd_id, pelaku.konteks))
            .await?;
        let entri = EntriLog::baru(
            pelaku.konteks,
            Aksi::IzinDiterbitkan,
            Some(Entitas::izin(&id)),
        );
        self.log.catat(&entri).await?;
        Ok(id)
    }
}

fn izin_baru(santri_id: String, dpd_id: String, konteks: &KonteksAksi) -> IzinBaru {
    IzinBaru {
        santri_id,
        dpd_id,
        diterbitkan_oleh: konteks.pengguna_id.clone(),
        diterbitkan_at: konteks.waktu,
        kedaluwarsa_at: kedaluwarsa_untuk(konteks.waktu),
    }
}

#[cfg(test)]
#[path = "penerbitan_tests.rs"]
mod tests;
