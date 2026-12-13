//! Server menerima aksi perangkat satu per satu (OFF-02, D-78). Aksi dengan ID yang sudah ada
//! dibalas dengan hasil tersimpan; aksi yang ditolak tetap disimpan agar bisa ditinjau di web.
//! Pemanggil menjalankan setiap aksi dalam transaksinya sendiri.

use crate::bersama::GalatPenyimpanan;
use crate::features::sinkron::domain::{
    AksiPerangkat, HasilAksi, IsiAksi, PemeriksaPengguna, PenanganJenisBarang, PenanganKedatangan,
    Penolakan, RepositoriAksi,
};

pub struct PortTerimaAksi<A, P, J, K> {
    pub aksi: A,
    pub pengguna: P,
    pub jenis_barang: J,
    pub kedatangan: K,
}

pub struct TerimaAksi<A, P, J, K> {
    port: PortTerimaAksi<A, P, J, K>,
}

impl<A, P, J, K> TerimaAksi<A, P, J, K>
where
    A: RepositoriAksi,
    P: PemeriksaPengguna,
    J: PenanganJenisBarang,
    K: PenanganKedatangan,
{
    pub fn new(port: PortTerimaAksi<A, P, J, K>) -> Self {
        Self { port }
    }

    pub async fn jalankan(&self, aksi: &AksiPerangkat) -> Result<HasilAksi, GalatPenyimpanan> {
        if let Some(tersimpan) = self.port.aksi.hasil_tersimpan(&aksi.id).await? {
            return Ok(tersimpan);
        }
        let hasil = self.proses(aksi).await?;
        self.port.aksi.simpan(aksi, &hasil).await?;
        Ok(hasil)
    }

    async fn proses(&self, aksi: &AksiPerangkat) -> Result<HasilAksi, GalatPenyimpanan> {
        if !self.port.pengguna.is_admin_aktif(&aksi.pengguna_id).await? {
            return Ok(HasilAksi::Ditolak(Penolakan::PenggunaTidakBerwenang));
        }
        match &aksi.isi {
            IsiAksi::JenisBarangBaru(jenis) => self.port.jenis_barang.satukan(aksi, jenis).await,
            IsiAksi::ScanMasuk(data) => self.port.kedatangan.scan_masuk(aksi, data).await,
            IsiAksi::ScanKeluar(data) => self.port.kedatangan.scan_keluar(aksi, data).await,
            IsiAksi::JenisTidakDikenal => Ok(HasilAksi::Ditolak(Penolakan::JenisAksiTidakDikenal)),
            IsiAksi::TidakSah => Ok(HasilAksi::Ditolak(Penolakan::IsiTidakSah)),
        }
    }
}

#[cfg(test)]
#[path = "terima_aksi_tests.rs"]
mod tests;
