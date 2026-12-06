use std::time::SystemTime;

use crate::bersama::{GalatPenyimpanan, KodeKesalahan};

use crate::features::akun::domain::{
    AkunMasuk, PemeriksaKredensial, RepositoriKunci, StatusKunci, Username,
};
use crate::features::log::domain::{Aksi, Entitas, EntriLog, KonteksAksi, PencatatAktivitas};

#[derive(Debug, thiserror::Error)]
pub enum GagalMasuk {
    /// Satu pesan untuk username salah, password salah, dan akun nonaktif (AUTH-01).
    #[error("username atau password salah")]
    KredensialSalah,
    #[error("terlalu banyak percobaan gagal")]
    Terkunci,
    #[error(transparent)]
    Penyimpanan(#[from] GalatPenyimpanan),
}

impl KodeKesalahan for GagalMasuk {
    fn kode(&self) -> &'static str {
        match self {
            Self::KredensialSalah => "kredensial_salah",
            Self::Terkunci => "akun_terkunci",
            Self::Penyimpanan(galat) => galat.kode(),
        }
    }
}

/// Login dengan username dan password, dengan kunci akun OP-08 (AUTH-01). Setiap percobaan
/// dicatat di log (LOG-01); login gagal menunjuk akun yang dicoba bila ada (D-56).
pub struct Masuk<K, R, L> {
    kredensial: K,
    kunci: R,
    log: L,
}

impl<K, R, L> Masuk<K, R, L>
where
    K: PemeriksaKredensial + Sync,
    R: RepositoriKunci + Sync,
    L: PencatatAktivitas + Sync,
{
    pub fn new(kredensial: K, kunci: R, log: L) -> Self {
        Self {
            kredensial,
            kunci,
            log,
        }
    }

    pub async fn jalankan(
        &self,
        username: &Username,
        konteks: &KonteksAksi,
    ) -> Result<K::Akun, GagalMasuk> {
        let hasil = self.coba(username, konteks.waktu).await;
        let entri = match &hasil {
            Ok(akun) => EntriLog::baru(&konteks.oleh(akun.id()), Aksi::LoginBerhasil, None),
            Err(GagalMasuk::Penyimpanan(_)) => return hasil,
            Err(galat @ (GagalMasuk::KredensialSalah | GagalMasuk::Terkunci)) => self
                .entri_gagal(username, konteks)
                .await?
                .dengan_alasan(galat.kode()),
        };
        self.log.catat(&entri).await?;
        hasil
    }

    /// Selama terkunci, password tidak diperiksa sama sekali.
    async fn coba(&self, username: &Username, sekarang: SystemTime) -> Result<K::Akun, GagalMasuk> {
        let status = self.kunci.baca(username).await?;
        if status.is_terkunci(sekarang) {
            return Err(GagalMasuk::Terkunci);
        }
        match self.kredensial.periksa(username).await? {
            Some(akun) if akun.is_aktif() => {
                if status != StatusKunci::default() {
                    self.kunci.simpan(username, StatusKunci::default()).await?;
                }
                Ok(akun)
            }
            Some(_) | None => {
                let baru = status.setelah_gagal(sekarang);
                self.kunci.simpan(username, baru).await?;
                Err(alasan_gagal(baru, sekarang))
            }
        }
    }

    /// Teks username tidak pernah dicatat; hanya ID akunnya bila username itu ada.
    async fn entri_gagal(
        &self,
        username: &Username,
        konteks: &KonteksAksi,
    ) -> Result<EntriLog, GalatPenyimpanan> {
        let akun = self.kredensial.cari_id(username).await?;
        let entitas = akun.as_deref().map(Entitas::pengguna);
        Ok(EntriLog::baru(konteks, Aksi::LoginGagal, entitas))
    }
}

fn alasan_gagal(status: StatusKunci, sekarang: SystemTime) -> GagalMasuk {
    if status.is_terkunci(sekarang) {
        return GagalMasuk::Terkunci;
    }
    GagalMasuk::KredensialSalah
}

#[cfg(test)]
#[path = "masuk_tests.rs"]
mod tests;
