//! Catat scan masuk (KED-01, TTP-01): diperiksa ulang pada waktu simpan, lalu kedatangan,
//! penitipan, dan aksi `scan_masuk` ditulis bersama. Kedatangan baru ada setelah penitipan
//! selesai, karena keduanya satu aksi (D-78).

use serde::{Deserialize, Serialize};

use super::{GagalKedatangan, periksa_aturan};
use crate::kedatangan::domain::{
    IzinLokal, KeadaanSantriLokal, KonteksPos, PembuatId, PenolakanMasuk, PenyimpananKedatangan,
    PermintaanPenitipan, RekamanPenitipan, RekamanScanMasuk, periksa_penitipan,
};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PermintaanScanMasuk {
    pub santri_id: String,
    pub kamar_id: String,
    /// Kosong bila santri tidak menitipkan barang (D-78).
    pub penitipan: Option<PermintaanPenitipan>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HasilCatatMasuk {
    pub kedatangan_id: String,
    pub kode_tanda_terima: Option<String>,
}

pub struct CatatScanMasuk<P, I> {
    penyimpanan: P,
    pembuat: I,
}

impl<P: PenyimpananKedatangan, I: PembuatId> CatatScanMasuk<P, I> {
    pub fn new(penyimpanan: P, pembuat: I) -> Self {
        Self {
            penyimpanan,
            pembuat,
        }
    }

    pub async fn jalankan(
        &self,
        permintaan: &PermintaanScanMasuk,
        konteks: &KonteksPos,
    ) -> Result<HasilCatatMasuk, GagalKedatangan> {
        let pengguna_id = konteks.pengguna()?;
        let (keadaan, izin, penitipan) = self.siapkan(permintaan, konteks).await?;
        let rekaman = RekamanScanMasuk {
            aksi_id: self.pembuat.id_baru(),
            pengguna_id,
            terjadi_at: konteks.terjadi_at(),
            waktu_masuk: konteks.awal_menit(),
            kedatangan_id: self.pembuat.id_baru(),
            santri_id: keadaan.santri_id,
            izin_id: izin.id,
            kamar_id: permintaan.kamar_id.clone(),
            penitipan,
        };
        self.simpan(rekaman).await
    }

    /// Aturan bersama, kamar, dan penitipan diperiksa pada waktu simpan.
    async fn siapkan(
        &self,
        permintaan: &PermintaanScanMasuk,
        konteks: &KonteksPos,
    ) -> Result<(KeadaanSantriLokal, IzinLokal, Option<RekamanPenitipan>), GagalKedatangan> {
        let keadaan = self
            .penyimpanan
            .keadaan_santri(&permintaan.santri_id)
            .await?;
        let (keadaan, izin) = periksa_aturan(keadaan, konteks.waktu)?;
        self.periksa_kamar(&keadaan, &permintaan.kamar_id).await?;
        let penitipan = self
            .penitipan(&keadaan, permintaan.penitipan.as_ref())
            .await?;
        Ok((keadaan, izin, penitipan))
    }

    async fn simpan(&self, rekaman: RekamanScanMasuk) -> Result<HasilCatatMasuk, GagalKedatangan> {
        self.penyimpanan.simpan_scan_masuk(&rekaman).await?;
        let kode_tanda_terima = rekaman.penitipan.map(|p| p.kode_tanda_terima);
        Ok(HasilCatatMasuk {
            kedatangan_id: rekaman.kedatangan_id,
            kode_tanda_terima,
        })
    }

    async fn periksa_kamar(
        &self,
        keadaan: &KeadaanSantriLokal,
        kamar_id: &str,
    ) -> Result<(), GagalKedatangan> {
        let kamar = self.penyimpanan.kamar(keadaan.jenis_kelamin).await?;
        if kamar.iter().any(|satu| satu.id == kamar_id) {
            Ok(())
        } else {
            Err(PenolakanMasuk::KamarTidakSesuai.into())
        }
    }

    async fn penitipan(
        &self,
        keadaan: &KeadaanSantriLokal,
        permintaan: Option<&PermintaanPenitipan>,
    ) -> Result<Option<RekamanPenitipan>, GagalKedatangan> {
        let Some(permintaan) = permintaan else {
            return Ok(None);
        };
        let loker = self.penyimpanan.loker(keadaan.jenis_kelamin).await?;
        let jenis_barang = self.penyimpanan.jenis_barang().await?;
        let barang = periksa_penitipan(permintaan, &loker, &jenis_barang)?;
        Ok(Some(RekamanPenitipan {
            id: self.pembuat.id_baru(),
            loker_id: permintaan.loker_id.clone(),
            kode_tanda_terima: self.pembuat.kode_tanda_terima(),
            barang: barang
                .into_iter()
                .map(|b| (self.pembuat.id_baru(), b))
                .collect(),
        }))
    }
}
