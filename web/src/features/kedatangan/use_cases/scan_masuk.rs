//! Scan masuk dari pos (KED-01, TTP-01, D-78, D-79). Semua pengecekan selesai sebelum menulis,
//! sehingga penolakan tidak meninggalkan data setengah jadi. Kedatangan dan penitipannya ditulis
//! bersama dalam transaksi aksi; izin menjadi `dipakai`.

use aturan::scan_masuk::{KeadaanSantri, periksa_scan_masuk};

use crate::bersama::{GalatPenyimpanan, waktu_aturan};
use crate::features::kedatangan::domain::{
    GagalScanMasuk, KeadaanMasuk, KedatanganMasuk, RepositoriKedatangan, ScanMasukBaru,
    bulatkan_menit,
};
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};
use crate::features::penitipan::domain::{
    BarangBaru, PenitipanBaru, RepositoriJenisBarangPerangkat, RepositoriPenitipan,
    TitipanKedatangan,
};
use crate::features::santri::domain::JenisKelamin;

pub struct PortScanMasuk<K, P, J, L> {
    pub kedatangan: K,
    pub penitipan: P,
    pub jenis_barang: J,
    pub log: L,
}

pub struct ScanMasuk<K, P, J, L> {
    port: PortScanMasuk<K, P, J, L>,
    konteks: KonteksAksi,
}

impl<K, P, J, L> ScanMasuk<K, P, J, L>
where
    K: RepositoriKedatangan,
    P: RepositoriPenitipan,
    J: RepositoriJenisBarangPerangkat,
    L: PencatatAktivitas,
{
    pub fn new(port: PortScanMasuk<K, P, J, L>, konteks: KonteksAksi) -> Self {
        Self { port, konteks }
    }

    pub async fn jalankan(&self, data: &ScanMasukBaru) -> Result<(), GagalScanMasuk> {
        let keadaan = self.periksa_santri(data).await?;
        self.periksa_kamar(data, keadaan.jenis_kelamin).await?;
        let titipan = self.siapkan_titipan(data, keadaan.jenis_kelamin).await?;
        let kedatangan = self.kedatangan(data, keadaan)?;
        self.port.kedatangan.simpan_masuk(&kedatangan).await?;
        self.catat(Aksi::ScanMasuk, Entitas::kedatangan(&kedatangan.id))
            .await?;
        if let Some(titipan) = titipan {
            self.port.penitipan.simpan(&titipan).await?;
            let entitas = Entitas::penitipan(&titipan.penitipan.id);
            self.catat(Aksi::BarangDititipkan, entitas).await?;
        }
        Ok(())
    }

    /// Aturan bersama pada waktu kejadian, lalu izin yang dipakai harus izin aktif santri itu.
    async fn periksa_santri(&self, data: &ScanMasukBaru) -> Result<KeadaanMasuk, GagalScanMasuk> {
        let keadaan = self.port.kedatangan.keadaan_masuk(&data.santri_id).await?;
        let keadaan = keadaan.ok_or(GagalScanMasuk::SantriTidakDitemukan)?;
        let aturan = KeadaanSantri {
            is_di_pondok: keadaan.is_di_pondok,
            izin_aktif_kedaluwarsa_at: keadaan
                .izin_aktif
                .as_ref()
                .map(|izin| waktu_aturan(izin.kedaluwarsa_at)),
            keluar_terakhir: keadaan.keluar_terakhir.map(waktu_aturan),
            is_nik_valid: keadaan.is_nik_valid,
        };
        periksa_scan_masuk(&aturan, waktu_aturan(self.waktu()))?;
        let izin = keadaan.izin_aktif.as_ref().map(|izin| izin.id.as_str());
        if izin != Some(data.izin_id.as_str()) {
            return Err(GagalScanMasuk::IzinTidakSesuai);
        }
        Ok(keadaan)
    }

    /// Kamar nonaktif tetap diterima: kedatangan yang sudah terjadi tetap sah (D-79).
    async fn periksa_kamar(
        &self,
        data: &ScanMasukBaru,
        jenis_kelamin: JenisKelamin,
    ) -> Result<(), GagalScanMasuk> {
        let kamar = self
            .port
            .kedatangan
            .jenis_kelamin_kamar(&data.kamar_id)
            .await?;
        if kamar != Some(jenis_kelamin) {
            return Err(GagalScanMasuk::KamarTidakSesuai);
        }
        Ok(())
    }

    async fn siapkan_titipan(
        &self,
        data: &ScanMasukBaru,
        jenis_kelamin: JenisKelamin,
    ) -> Result<Option<TitipanKedatangan>, GagalScanMasuk> {
        let Some(penitipan) = &data.penitipan else {
            return Ok(None);
        };
        self.periksa_penitipan(penitipan, jenis_kelamin).await?;
        Ok(Some(TitipanKedatangan {
            kedatangan_id: data.kedatangan_id.clone(),
            dititipkan_at: self.waktu(),
            penitipan: self.dengan_id_server(penitipan).await?,
        }))
    }

    /// Loker boleh dipakai bersama (D-30), asal untuk jenis kelamin santri.
    async fn periksa_penitipan(
        &self,
        penitipan: &PenitipanBaru,
        jenis_kelamin: JenisKelamin,
    ) -> Result<(), GagalScanMasuk> {
        let loker = self
            .port
            .penitipan
            .jenis_kelamin_loker(&penitipan.loker_id)
            .await?;
        if loker != Some(jenis_kelamin) {
            return Err(GagalScanMasuk::LokerTidakSesuai);
        }
        let kode = &penitipan.kode_tanda_terima;
        if self
            .port
            .penitipan
            .is_kode_tanda_terima_dipakai(kode)
            .await?
        {
            return Err(GagalScanMasuk::KodeTandaTerimaDipakai);
        }
        Ok(())
    }

    /// Jenis barang buatan perangkat yang sudah digabung memakai ID server (alias, D-78).
    async fn dengan_id_server(
        &self,
        penitipan: &PenitipanBaru,
    ) -> Result<PenitipanBaru, GagalScanMasuk> {
        let mut barang = Vec::with_capacity(penitipan.barang.len());
        for satu in &penitipan.barang {
            let id = self
                .port
                .jenis_barang
                .id_server(&satu.jenis_barang_id)
                .await?;
            let jenis_barang_id = id.ok_or(GagalScanMasuk::JenisBarangTidakDitemukan)?;
            barang.push(BarangBaru {
                jenis_barang_id,
                ..satu.clone()
            });
        }
        Ok(PenitipanBaru {
            barang,
            ..penitipan.clone()
        })
    }

    fn kedatangan(
        &self,
        data: &ScanMasukBaru,
        keadaan: KeadaanMasuk,
    ) -> Result<KedatanganMasuk, GalatPenyimpanan> {
        let tanpa = |apa: &str| GalatPenyimpanan::dari(format!("scan masuk tanpa {apa}"));
        Ok(KedatanganMasuk {
            id: data.kedatangan_id.clone(),
            santri_id: data.santri_id.clone(),
            izin_id: data.izin_id.clone(),
            kamar_id: data.kamar_id.clone(),
            domisili_id: keadaan.domisili_id.ok_or_else(|| tanpa("domisili"))?,
            waktu_masuk: self.waktu(),
            dicatat_oleh: self
                .konteks
                .pengguna_id
                .clone()
                .ok_or_else(|| tanpa("pengguna"))?,
            perangkat_id: self
                .konteks
                .perangkat_id
                .clone()
                .ok_or_else(|| tanpa("perangkat"))?,
        })
    }

    fn waktu(&self) -> std::time::SystemTime {
        bulatkan_menit(self.konteks.waktu)
    }

    async fn catat(&self, aksi: Aksi, entitas: Entitas) -> Result<(), GalatPenyimpanan> {
        let entri = EntriLog::baru(&self.konteks, aksi, Some(entitas));
        self.port.log.catat(&entri).await
    }
}

#[cfg(test)]
#[path = "scan_masuk_tests.rs"]
mod tests;
