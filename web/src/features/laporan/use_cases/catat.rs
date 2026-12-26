use crate::bersama::GalatPenyimpanan;
use crate::features::log::domain::{Aksi, EntriLog, KonteksAksi, PencatatAktivitas};

/// `alasan` berisi nama laporan dan filternya: kode wilayah, ID, dan tanggal, tanpa nama.
pub async fn catat_ekspor(
    log: &impl PencatatAktivitas,
    konteks: &KonteksAksi,
    alasan: &str,
) -> Result<(), GalatPenyimpanan> {
    let entri = EntriLog::baru(konteks, Aksi::LaporanDiekspor, None).dengan_alasan(alasan);
    log.catat(&entri).await
}
