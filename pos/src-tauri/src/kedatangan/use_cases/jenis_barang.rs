//! Jenis barang baru dari dropdown penitipan, juga saat offline (TTP-01, D-78). Nama yang sudah
//! ada di salinan lokal (tanpa membedakan huruf besar/kecil) dipakai lagi tanpa aksi baru; nama
//! yang sama di server digabung saat sinkron.

use super::GagalKedatangan;
use crate::kedatangan::domain::{
    JenisBarang, KonteksPos, PembuatId, PenolakanMasuk, PenyimpananKedatangan,
    RekamanJenisBarangBaru,
};

pub struct TambahJenisBarang<P, I> {
    penyimpanan: P,
    pembuat: I,
}

impl<P: PenyimpananKedatangan, I: PembuatId> TambahJenisBarang<P, I> {
    pub fn new(penyimpanan: P, pembuat: I) -> Self {
        Self {
            penyimpanan,
            pembuat,
        }
    }

    pub async fn jalankan(
        &self,
        nama: &str,
        konteks: &KonteksPos,
    ) -> Result<JenisBarang, GagalKedatangan> {
        let pengguna_id = konteks.pengguna()?;
        let nama = rapikan_nama(nama)?;
        if let Some(ada) = self.nama_sama(&nama).await? {
            return Ok(ada);
        }
        let jenis = JenisBarang {
            id: self.pembuat.id_baru(),
            nama,
        };
        let rekaman = RekamanJenisBarangBaru {
            aksi_id: self.pembuat.id_baru(),
            pengguna_id,
            terjadi_at: konteks.terjadi_at(),
            jenis,
        };
        self.penyimpanan.simpan_jenis_barang_baru(&rekaman).await?;
        Ok(rekaman.jenis)
    }

    /// Jenis bernama sama tanpa membedakan huruf besar/kecil, bila sudah ada.
    async fn nama_sama(&self, nama: &str) -> Result<Option<JenisBarang>, GagalKedatangan> {
        let semua = self.penyimpanan.jenis_barang().await?;
        Ok(semua
            .into_iter()
            .find(|j| j.nama.to_lowercase() == nama.to_lowercase()))
    }
}

/// Spasi di tepi dan berulang dirapikan; nama kosong ditolak.
fn rapikan_nama(nama: &str) -> Result<String, PenolakanMasuk> {
    let nama = nama.split_whitespace().collect::<Vec<_>>().join(" ");
    if nama.is_empty() {
        Err(PenolakanMasuk::NamaJenisBarangKosong)
    } else {
        Ok(nama)
    }
}
