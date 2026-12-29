//! Koreksi kedatangan oleh Admin di web (KED-04, D-85): waktu masuk dan keluar diperbaiki dengan
//! alasan wajib, dan setiap kolom yang berubah disimpan permanen sebagai koreksi. Waktu sekarang
//! datang sebagai argumen.

use std::time::SystemTime;

use crate::bersama::KodeKesalahan;

use super::bulatkan_menit;

pub const ALASAN_KOREKSI_MAKS: usize = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KolomKoreksi {
    WaktuMasuk,
    WaktuKeluar,
}

impl KolomKoreksi {
    pub fn kode(self) -> &'static str {
        match self {
            Self::WaktuMasuk => "waktu_masuk",
            Self::WaktuKeluar => "waktu_keluar",
        }
    }

    pub fn dari_kode(kode: &str) -> Option<Self> {
        [Self::WaktuMasuk, Self::WaktuKeluar]
            .into_iter()
            .find(|kolom| kolom.kode() == kode)
    }
}

/// Kedatangan yang akan dikoreksi, dengan santri untuk judul halaman.
#[derive(Clone, PartialEq, Eq)]
pub struct KedatanganUntukKoreksi {
    pub id: String,
    pub santri_id: String,
    pub nama_santri: String,
    pub nomor_santri: Option<String>,
    pub waktu_masuk: SystemTime,
    /// Kosong = kedatangan aktif.
    pub waktu_keluar: Option<SystemTime>,
}

/// Waktu masuk dan keluar yang diisi Admin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WaktuKedatangan {
    pub masuk: SystemTime,
    pub keluar: Option<SystemTime>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PerubahanWaktu {
    pub kolom: KolomKoreksi,
    pub lama: SystemTime,
    pub baru: SystemTime,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum GagalKoreksi {
    #[error("waktu keluar tidak setelah waktu masuk")]
    KeluarSebelumMasuk,
    #[error("waktu di masa depan")]
    DiMasaDepan,
    #[error("kedatangan masih aktif")]
    KedatanganAktif,
    #[error("waktu keluar wajib")]
    KeluarWajib,
    #[error("tidak ada perubahan")]
    TidakAdaPerubahan,
}

impl KodeKesalahan for GagalKoreksi {
    fn kode(&self) -> &'static str {
        match self {
            Self::KeluarSebelumMasuk => "waktu_keluar_sebelum_masuk",
            Self::DiMasaDepan => "waktu_di_masa_depan",
            Self::KedatanganAktif => "kedatangan_masih_aktif",
            Self::KeluarWajib => "waktu_keluar_wajib",
            Self::TidakAdaPerubahan => "koreksi_tanpa_perubahan",
        }
    }
}

impl KedatanganUntukKoreksi {
    /// Kolom yang berubah, presisi menit. Kedatangan aktif ditutup lewat scan keluar di pos, jadi
    /// waktu keluar hanya bisa dikoreksi bila sudah ada.
    pub fn perubahan(
        &self,
        baru: &WaktuKedatangan,
        sekarang: SystemTime,
    ) -> Result<Vec<PerubahanWaktu>, GagalKoreksi> {
        let masuk = bulatkan_menit(baru.masuk);
        let keluar = self.keluar_baru(baru.keluar)?;
        if masuk.max(keluar.unwrap_or(masuk)) > sekarang {
            return Err(GagalKoreksi::DiMasaDepan);
        }
        if keluar.is_some_and(|keluar| keluar <= masuk) {
            return Err(GagalKoreksi::KeluarSebelumMasuk);
        }
        let perubahan = self.bandingkan(masuk, keluar);
        if perubahan.is_empty() {
            return Err(GagalKoreksi::TidakAdaPerubahan);
        }
        Ok(perubahan)
    }

    fn keluar_baru(&self, keluar: Option<SystemTime>) -> Result<Option<SystemTime>, GagalKoreksi> {
        match (self.waktu_keluar, keluar) {
            (None, Some(_)) => Err(GagalKoreksi::KedatanganAktif),
            (Some(_), None) => Err(GagalKoreksi::KeluarWajib),
            (_, keluar) => Ok(keluar.map(bulatkan_menit)),
        }
    }

    fn bandingkan(&self, masuk: SystemTime, keluar: Option<SystemTime>) -> Vec<PerubahanWaktu> {
        let pasangan = [
            (
                KolomKoreksi::WaktuMasuk,
                Some(self.waktu_masuk),
                Some(masuk),
            ),
            (KolomKoreksi::WaktuKeluar, self.waktu_keluar, keluar),
        ];
        let berubah = pasangan.into_iter().filter_map(|(kolom, lama, baru)| {
            let (lama, baru) = lama.zip(baru)?;
            (lama != baru).then_some(PerubahanWaktu { kolom, lama, baru })
        });
        berubah.collect()
    }
}

/// Nama santri tidak ditampilkan di Debug (PRIV-01).
impl std::fmt::Debug for KedatanganUntukKoreksi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KedatanganUntukKoreksi")
            .field("id", &self.id)
            .field("santri_id", &self.santri_id)
            .finish_non_exhaustive()
    }
}

/// Alasan koreksi: tidak kosong setelah spasi di tepi dibuang, paling panjang 500 karakter.
#[derive(Clone, PartialEq, Eq)]
pub struct AlasanKoreksi(String);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AlasanTidakSah {
    #[error("alasan koreksi kosong")]
    Kosong,
    #[error("alasan koreksi terlalu panjang")]
    TerlaluPanjang,
}

impl KodeKesalahan for AlasanTidakSah {
    fn kode(&self) -> &'static str {
        match self {
            Self::Kosong => "alasan_koreksi_kosong",
            Self::TerlaluPanjang => "alasan_koreksi_terlalu_panjang",
        }
    }
}

impl AlasanKoreksi {
    pub fn baru(teks: &str) -> Result<Self, AlasanTidakSah> {
        let teks = teks.trim();
        if teks.is_empty() {
            return Err(AlasanTidakSah::Kosong);
        }
        if teks.chars().count() > ALASAN_KOREKSI_MAKS {
            return Err(AlasanTidakSah::TerlaluPanjang);
        }
        Ok(Self(teks.to_owned()))
    }

    pub fn teks(&self) -> &str {
        &self.0
    }
}

/// Alasan diketik bebas dan bisa menyebut nama (PRIV-01).
impl std::fmt::Debug for AlasanKoreksi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AlasanKoreksi(..)")
    }
}

/// Koreksi yang siap disimpan bersama perubahan kedatangannya.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KoreksiBaru {
    pub kedatangan_id: String,
    pub santri_id: String,
    pub perubahan: Vec<PerubahanWaktu>,
    pub alasan: AlasanKoreksi,
    pub oleh: String,
    pub waktu: SystemTime,
}

/// Koreksi yang sudah tersimpan, untuk ditampilkan.
#[derive(Clone, PartialEq, Eq)]
pub struct KoreksiTercatat {
    pub kolom: KolomKoreksi,
    pub nilai_lama: SystemTime,
    pub nilai_baru: SystemTime,
    pub alasan: String,
    pub oleh: Option<String>,
    pub waktu: SystemTime,
}

impl std::fmt::Debug for KoreksiTercatat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("KoreksiTercatat")
            .field("kolom", &self.kolom)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "koreksi_tests.rs"]
mod tests;
