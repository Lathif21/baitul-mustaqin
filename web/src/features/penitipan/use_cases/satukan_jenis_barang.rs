//! Jenis barang baru dari pos (TTP-01, D-78). Nama yang sudah ada (tanpa membedakan huruf
//! besar/kecil) digabung: ID buatan perangkat menjadi alias jenis yang sudah ada, sehingga aksi
//! lain yang memakai ID itu tetap diterima. Mengirim ID yang sama lagi tidak membuat apa pun.

use crate::bersama::GalatPenyimpanan;
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};
use crate::features::penitipan::domain::{
    GagalSatukanJenisBarang, GagalSimpanJenisBarang, RepositoriJenisBarangPerangkat,
    RingkasanJenisBarang,
};

pub struct SatukanJenisBarang<R, L> {
    jenis_barang: R,
    log: L,
    konteks: KonteksAksi,
}

impl<R: RepositoriJenisBarangPerangkat, L: PencatatAktivitas> SatukanJenisBarang<R, L> {
    pub fn new(jenis_barang: R, log: L, konteks: KonteksAksi) -> Self {
        Self {
            jenis_barang,
            log,
            konteks,
        }
    }

    /// ID jenis barang di server untuk ID buatan perangkat.
    pub async fn jalankan(
        &self,
        id_perangkat: &str,
        nama: &str,
    ) -> Result<String, GagalSatukanJenisBarang> {
        let nama = nama.trim();
        if nama.is_empty() {
            return Err(GagalSatukanJenisBarang::NamaKosong);
        }
        if let Some(id) = self.jenis_barang.id_server(id_perangkat).await? {
            return Ok(id);
        }
        if let Some(id) = self.jenis_barang.temukan_nama(nama).await? {
            return self.gabungkan(id_perangkat, id).await;
        }
        self.buat(id_perangkat, nama).await
    }

    async fn buat(&self, id: &str, nama: &str) -> Result<String, GagalSatukanJenisBarang> {
        let jenis = RingkasanJenisBarang {
            id: id.to_owned(),
            nama: nama.to_owned(),
        };
        match self.jenis_barang.buat_dengan_id(&jenis).await {
            Ok(()) => {}
            // Perangkat lain baru saja membuat nama yang sama: gabungkan ke jenis itu.
            Err(GagalSimpanJenisBarang::NamaSudahAda | GagalSimpanJenisBarang::TidakDitemukan) => {
                let sama = self.jenis_barang.temukan_nama(nama).await?;
                let sama =
                    sama.ok_or_else(|| GalatPenyimpanan::dari("jenis bernama sama hilang"))?;
                return self.gabungkan(id, sama).await;
            }
            Err(GagalSimpanJenisBarang::Penyimpanan(galat)) => return Err(galat.into()),
        }
        self.catat(Aksi::JenisBarangDibuat, id).await?;
        Ok(jenis.id)
    }

    async fn gabungkan(
        &self,
        id_perangkat: &str,
        tujuan: String,
    ) -> Result<String, GagalSatukanJenisBarang> {
        self.jenis_barang
            .tambah_alias(id_perangkat, &tujuan)
            .await?;
        self.catat(Aksi::JenisBarangDigabung, &tujuan).await?;
        Ok(tujuan)
    }

    async fn catat(&self, aksi: Aksi, id: &str) -> Result<(), GagalSatukanJenisBarang> {
        let entri = EntriLog::baru(&self.konteks, aksi, Some(Entitas::jenis_barang(id)));
        Ok(self.log.catat(&entri).await?)
    }
}

#[cfg(test)]
#[path = "satukan_jenis_barang_tests.rs"]
mod tests;
