//! Admin menekan "Simpan ke data santri" (IMP-04 s.d. IMP-06, D-70), lalu job penyimpan
//! menyimpan baris urut nomor dan menutup batch.

use crate::features::impor::domain::{
    AntreanImpor, BarisSiap, LaporanImpor, RepositoriSimpanImpor, RingkasanBatch, StatusBatch,
    urutkan_untuk_nomor,
};
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};

use super::simpan_santri::GagalSimpanImpor;

/// Adaptor yang dipakai saat penyimpanan dimulai, dikelompokkan agar konstruktor satu parameter.
pub struct PortMulaiSimpan<L, S, A, P> {
    pub laporan: L,
    pub simpan: S,
    pub antrean: A,
    pub log: P,
}

/// Dijalankan di dalam transaksi: tanda mulai, job, dan entri log tersimpan bersama.
pub struct MulaiSimpanImpor<L, S, A, P> {
    port: PortMulaiSimpan<L, S, A, P>,
}

impl<L, S, A, P> MulaiSimpanImpor<L, S, A, P>
where
    L: LaporanImpor,
    S: RepositoriSimpanImpor,
    A: AntreanImpor,
    P: PencatatAktivitas,
{
    pub fn new(port: PortMulaiSimpan<L, S, A, P>) -> Self {
        Self { port }
    }

    pub async fn jalankan(
        &self,
        batch_id: &str,
        konteks: &KonteksAksi,
    ) -> Result<(), GagalSimpanImpor> {
        let ringkasan = self.port.laporan.ringkasan(batch_id).await?;
        periksa_siap(&ringkasan.ok_or(GagalSimpanImpor::TidakDitemukan)?)?;
        if !self.port.simpan.mulai_simpan(batch_id).await? {
            return Err(GagalSimpanImpor::SudahDisimpan);
        }
        self.port.antrean.kirim_simpan(batch_id).await?;
        let entitas = Some(Entitas::impor_batch(batch_id));
        let entri = EntriLog::baru(konteks, Aksi::ImporDisimpan, entitas);
        Ok(self.port.log.catat(&entri).await?)
    }
}

/// Batch selesai dibaca, punya baris terbaca, dan semua kab/kotanya sudah cocok (IMP-03).
fn periksa_siap(ringkasan: &RingkasanBatch) -> Result<(), GagalSimpanImpor> {
    let is_disimpan = matches!(
        ringkasan.status,
        StatusBatch::PerluTinjau | StatusBatch::Selesai
    );
    if ringkasan.sedang_disimpan || is_disimpan {
        return Err(GagalSimpanImpor::SudahDisimpan);
    }
    let is_terbaca = ringkasan.status == StatusBatch::Diproses && !ringkasan.sedang_dibaca;
    if !is_terbaca || ringkasan.hitungan.terbaca == 0 {
        return Err(GagalSimpanImpor::BelumSiap);
    }
    if ringkasan.hitungan.kabkota_belum_cocok > 0 {
        return Err(GagalSimpanImpor::KabkotaBelumCocok);
    }
    Ok(())
}

/// Isi job penyimpan, di luar penyimpanan per baris ([`super::SimpanBarisLama`]).
pub struct SimpanBatchImpor<S> {
    simpan: S,
}

impl<S: RepositoriSimpanImpor> SimpanBatchImpor<S> {
    pub fn new(simpan: S) -> Self {
        Self { simpan }
    }

    /// Baris yang belum disimpan, urut agar nomor per tanggal per DPD mengikuti IMP-04.
    pub async fn baris_urut(&self, batch_id: &str) -> Result<Vec<BarisSiap>, GagalSimpanImpor> {
        let mut baris = self.simpan.baris_siap(batch_id).await?;
        urutkan_untuk_nomor(&mut baris);
        Ok(baris)
    }

    pub async fn selesai(&self, batch_id: &str) -> Result<(), GagalSimpanImpor> {
        Ok(self.simpan.selesai_simpan(batch_id).await?)
    }
}
