//! Scan keluar dari pos (KED-02, TTP-03, D-78, D-79). Keluar sebelum 7 × 24 jam wajib dengan
//! alasan (OP-01); penitipan aktif wajib diambil di aksi yang sama (D-29). Alasan disimpan di
//! kedatangan; log hanya mencatat kodenya.

use std::time::SystemTime;

use aturan::kedatangan::is_keluar_sebelum_seminggu;

use crate::bersama::{GalatPenyimpanan, waktu_aturan};
use crate::features::kedatangan::domain::{
    GagalScanKeluar, KedatanganAktif, KedatanganKeluar, RepositoriKedatangan, ScanKeluarBaru,
    bulatkan_menit,
};
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};
use crate::features::penitipan::domain::{
    CaraAmbil, Pengambilan, PengambilanPada, RepositoriPenitipan,
};

pub struct PortScanKeluar<K, P, L> {
    pub kedatangan: K,
    pub penitipan: P,
    pub log: L,
}

pub struct ScanKeluar<K, P, L> {
    port: PortScanKeluar<K, P, L>,
    konteks: KonteksAksi,
}

impl<K, P, L> ScanKeluar<K, P, L>
where
    K: RepositoriKedatangan,
    P: RepositoriPenitipan,
    L: PencatatAktivitas,
{
    pub fn new(port: PortScanKeluar<K, P, L>, konteks: KonteksAksi) -> Self {
        Self { port, konteks }
    }

    pub async fn jalankan(&self, data: &ScanKeluarBaru) -> Result<(), GagalScanKeluar> {
        let aktif = self.port.kedatangan.aktif(&data.kedatangan_id).await?;
        let aktif = aktif.ok_or(GagalScanKeluar::KedatanganTidakAktif)?;
        let is_awal = self.periksa_waktu(&aktif, data)?;
        self.periksa_barang(data).await?;
        let keluar = self.keluar(data, is_awal)?;
        self.port.kedatangan.simpan_keluar(&keluar).await?;
        let alasan = is_awal.then_some("keluar_sebelum_seminggu");
        let entri = self.entri(Aksi::ScanKeluar, Entitas::kedatangan(&keluar.id));
        self.port.log.catat(&dengan_alasan(entri, alasan)).await?;
        if let Some(pengambilan) = &data.pengambilan {
            self.ambil(pengambilan).await?;
        }
        Ok(())
    }

    /// Apakah keluar sebelum seminggu; tanpa alasan, itu ditolak.
    fn periksa_waktu(
        &self,
        aktif: &KedatanganAktif,
        data: &ScanKeluarBaru,
    ) -> Result<bool, GagalScanKeluar> {
        if self.waktu() <= aktif.waktu_masuk {
            return Err(GagalScanKeluar::WaktuKeluarTidakSah);
        }
        let masuk = waktu_aturan(aktif.waktu_masuk);
        let is_awal = is_keluar_sebelum_seminggu(masuk, waktu_aturan(self.waktu()));
        if is_awal && data.alasan_keluar_awal.is_none() {
            return Err(GagalScanKeluar::AlasanKeluarAwalWajib);
        }
        Ok(is_awal)
    }

    async fn periksa_barang(&self, data: &ScanKeluarBaru) -> Result<(), GagalScanKeluar> {
        let aktif = self.port.penitipan.aktif_untuk(&data.kedatangan_id).await?;
        let diambil = data.pengambilan.as_ref().map(|ambil| &ambil.penitipan_id);
        match (aktif, diambil) {
            (None, None) => Ok(()),
            (Some(_), None) => Err(GagalScanKeluar::BarangBelumDikembalikan),
            (Some(aktif), Some(diambil)) if &aktif == diambil => Ok(()),
            (Some(_) | None, Some(_)) => Err(GagalScanKeluar::PenitipanTidakSesuai),
        }
    }

    fn keluar(
        &self,
        data: &ScanKeluarBaru,
        is_awal: bool,
    ) -> Result<KedatanganKeluar, GalatPenyimpanan> {
        let pengguna = self.konteks.pengguna_id.clone();
        Ok(KedatanganKeluar {
            id: data.kedatangan_id.clone(),
            waktu_keluar: self.waktu(),
            dicatat_oleh: pengguna
                .ok_or_else(|| GalatPenyimpanan::dari("scan keluar tanpa pengguna"))?,
            alasan_keluar_awal: data.alasan_keluar_awal.clone().filter(|_| is_awal),
        })
    }

    /// Pengambilan dengan kartu santri berarti tanda terima hilang (D-28).
    async fn ambil(&self, pengambilan: &Pengambilan) -> Result<(), GalatPenyimpanan> {
        let pada = PengambilanPada {
            pengambilan: pengambilan.clone(),
            diambil_at: self.waktu(),
        };
        self.port.penitipan.ambil(&pada).await?;
        let alasan = match pengambilan.cara_ambil {
            CaraAmbil::TandaTerima => None,
            CaraAmbil::KartuSantri => Some("tanpa_tanda_terima"),
        };
        let entitas = Entitas::penitipan(&pengambilan.penitipan_id);
        let entri = self.entri(Aksi::BarangDiambil, entitas);
        self.port.log.catat(&dengan_alasan(entri, alasan)).await
    }

    fn waktu(&self) -> SystemTime {
        bulatkan_menit(self.konteks.waktu)
    }

    fn entri(&self, aksi: Aksi, entitas: Entitas) -> EntriLog {
        EntriLog::baru(&self.konteks, aksi, Some(entitas))
    }
}

fn dengan_alasan(entri: EntriLog, alasan: Option<&str>) -> EntriLog {
    match alasan {
        Some(alasan) => entri.dengan_alasan(alasan),
        None => entri,
    }
}

#[cfg(test)]
#[path = "scan_keluar_tests.rs"]
mod tests;
