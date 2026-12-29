//! Scan keluar (KED-02, TTP-03): periksa kedatangan aktif, cocokkan bukti pengambilan barang,
//! lalu catat kedatangan selesai beserta aksi `scan_keluar` (D-79).

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use super::GagalKedatangan;
use crate::kedatangan::domain::{
    IsianKeluar, KedatanganAktifLokal, KonfirmasiPengambilan, KonteksPos, PembuatId,
    PenitipanLokal, PenolakanKeluar, PenyimpananKeluar, RekamanScanKeluar, awal_menit,
    periksa_keluar, periksa_pengambilan,
};

/// Yang ditampilkan di layar scan keluar.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PilihanKeluar {
    pub kedatangan_id: String,
    pub kamar_nomor: String,
    /// RFC 3339 UTC; tampilan memformatnya ke WIB.
    pub waktu_masuk: String,
    pub is_keluar_sebelum_seminggu: bool,
    pub penitipan: Option<PenitipanLokal>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PermintaanScanKeluar {
    pub santri_id: String,
    #[serde(flatten)]
    pub isian: IsianKeluar,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HasilCatatKeluar {
    pub kedatangan_id: String,
}

async fn kedatangan_aktif<P: PenyimpananKeluar>(
    penyimpanan: &P,
    santri_id: &str,
) -> Result<KedatanganAktifLokal, GagalKedatangan> {
    let kedatangan = penyimpanan.kedatangan_aktif(santri_id).await?;
    Ok(kedatangan.ok_or(PenolakanKeluar::KedatanganTidakAktif)?)
}

pub struct PeriksaScanKeluar<P> {
    penyimpanan: P,
}

impl<P: PenyimpananKeluar> PeriksaScanKeluar<P> {
    pub fn new(penyimpanan: P) -> Self {
        Self { penyimpanan }
    }

    pub async fn jalankan(
        &self,
        santri_id: &str,
        waktu: Timestamp,
    ) -> Result<PilihanKeluar, GagalKedatangan> {
        let kedatangan = kedatangan_aktif(&self.penyimpanan, santri_id).await?;
        let masuk = kedatangan.waktu_masuk;
        Ok(PilihanKeluar {
            kedatangan_id: kedatangan.id,
            kamar_nomor: kedatangan.kamar_nomor,
            waktu_masuk: masuk.to_string(),
            is_keluar_sebelum_seminggu: aturan::kedatangan::is_keluar_sebelum_seminggu(
                masuk,
                awal_menit(waktu),
            ),
            penitipan: kedatangan.penitipan,
        })
    }

    /// Bukti pengambilan diperiksa saat discan, agar Admin langsung tahu bila keliru (TTP-03).
    pub async fn cocokkan(
        &self,
        santri_id: &str,
        konfirmasi: &KonfirmasiPengambilan,
    ) -> Result<(), GagalKedatangan> {
        let kedatangan = kedatangan_aktif(&self.penyimpanan, santri_id).await?;
        periksa_pengambilan(&kedatangan, Some(konfirmasi))?;
        Ok(())
    }
}

pub struct CatatScanKeluar<P, I> {
    penyimpanan: P,
    pembuat: I,
}

impl<P: PenyimpananKeluar, I: PembuatId> CatatScanKeluar<P, I> {
    pub fn new(penyimpanan: P, pembuat: I) -> Self {
        Self {
            penyimpanan,
            pembuat,
        }
    }

    pub async fn jalankan(
        &self,
        permintaan: &PermintaanScanKeluar,
        konteks: &KonteksPos,
    ) -> Result<HasilCatatKeluar, GagalKedatangan> {
        let pengguna_id = konteks.pengguna()?;
        let kedatangan = kedatangan_aktif(&self.penyimpanan, &permintaan.santri_id).await?;
        let waktu_keluar = konteks.awal_menit();
        let keluar = periksa_keluar(&kedatangan, &permintaan.isian, waktu_keluar)?;
        let rekaman = RekamanScanKeluar {
            aksi_id: self.pembuat.id_baru(),
            pengguna_id,
            terjadi_at: konteks.terjadi_at(),
            waktu_keluar,
            kedatangan_id: kedatangan.id,
            santri_id: kedatangan.santri_id,
            keluar,
        };
        self.penyimpanan.simpan_scan_keluar(&rekaman).await?;
        Ok(HasilCatatKeluar {
            kedatangan_id: rekaman.kedatangan_id,
        })
    }
}
