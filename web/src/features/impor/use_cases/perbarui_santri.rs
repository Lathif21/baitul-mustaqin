//! Impor ulang (IMP-07, D-71): baris yang sama dengan santri dari impor sebelumnya hanya
//! melengkapi isian santri itu yang masih kosong.

use crate::features::dpd::domain::RepositoriDpd;
use crate::features::impor::domain::{
    BarisNormal, HasilSimpan, RepositoriSimpanImpor, TandaLama, susun_santri,
};
use crate::features::santri::domain::{
    GagalSimpanSantri, RepositoriKunciDihapus, RepositoriSantriLama, RepositoriUrutanNomor,
    SantriLamaAda,
};
use crate::features::wilayah::domain::RepositoriWilayah;

use super::{BarisBerkabkota, GagalSimpanImpor, SimpanBarisLama};

/// Santri yang dilengkapi beserta baris sumbernya.
struct Pelengkapan<'a> {
    normal: &'a BarisNormal,
    ada: &'a SantriLamaAda,
}

impl<W, R, D, S, I, K> SimpanBarisLama<W, R, D, S, I, K>
where
    W: RepositoriWilayah,
    R: RepositoriUrutanNomor,
    D: RepositoriDpd,
    S: RepositoriSantriLama,
    I: RepositoriSimpanImpor,
    K: RepositoriKunciDihapus,
{
    pub(super) async fn perbarui(
        &self,
        baris: &BarisBerkabkota<'_>,
        ada: &SantriLamaAda,
    ) -> Result<HasilSimpan, GagalSimpanImpor> {
        let tanda = self.tanda_perbarui(baris, ada).await?;
        let pelengkapan = Pelengkapan {
            normal: baris.normal,
            ada,
        };
        self.lengkapi(&pelengkapan, tanda).await?;
        Ok(HasilSimpan::Diperbarui {
            santri_id: ada.id.clone(),
        })
    }

    /// Nomor santri hanya dibuat bila santri belum bernomor, dari kab/kota domisili terkininya;
    /// NIK hanya dicoba bila santri belum ber-NIK.
    async fn tanda_perbarui(
        &self,
        baris: &BarisBerkabkota<'_>,
        ada: &SantriLamaAda,
    ) -> Result<TandaLama, GagalSimpanImpor> {
        let baris = BarisBerkabkota {
            kabkota: &ada.kode_kabkota,
            ..*baris
        };
        let mut tanda = self.tandai(&baris).await?;
        if !ada.is_bernomor {
            tanda.nomor = self.nomor_untuk(&baris).await?;
        }
        if ada.is_ber_nik {
            tanda.nik = None;
        }
        Ok(tanda)
    }

    /// NIK yang sudah dipakai santri lain disimpan sebagai identitas lama, seperti santri baru.
    async fn lengkapi(
        &self,
        pelengkapan: &Pelengkapan<'_>,
        tanda: TandaLama,
    ) -> Result<(), GagalSimpanImpor> {
        let (santri, normal) = (&self.port.santri, pelengkapan.normal);
        let id = pelengkapan.ada.id.as_str();
        match santri.lengkapi(id, &susun_santri(normal, &tanda)).await {
            Ok(()) => Ok(()),
            Err(GagalSimpanSantri::NikSudahDipakai) if tanda.nik.is_some() => {
                let tanda = TandaLama { nik: None, ..tanda };
                Ok(santri.lengkapi(id, &susun_santri(normal, &tanda)).await?)
            }
            Err(galat) => Err(galat.into()),
        }
    }
}
