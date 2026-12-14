//! Kedatangan santri di sistem untuk profil (SAN-05, D-82): status dan urutan (KED-03, D-05),
//! kedatangan aktif dengan penitipannya, dan lama tinggal. Waktu sekarang datang sebagai argumen.

use std::time::SystemTime;

pub use aturan::kedatangan::StatusKedatangan;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KedatanganTercatat {
    pub id: String,
    pub waktu_masuk: SystemTime,
    /// Kosong = kedatangan aktif.
    pub waktu_keluar: Option<SystemTime>,
    pub nomor_kamar: String,
    pub alasan_keluar_awal: Option<String>,
    /// Penitipan kedatangan ini, bila santri menitipkan barang (TTP-04).
    pub penitipan_id: Option<String>,
    /// Hanya dimuat untuk kedatangan aktif.
    pub penitipan: Option<PenitipanTercatat>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PenitipanTercatat {
    pub kode_loker: String,
    pub dititipkan_at: SystemTime,
    pub barang: Vec<BarangTercatat>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BarangTercatat {
    pub jenis: String,
    pub jumlah: u32,
    pub keterangan: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LamaTinggal {
    pub hari: u64,
    pub jam: u64,
}

impl KedatanganTercatat {
    pub fn is_aktif(&self) -> bool {
        self.waktu_keluar.is_none()
    }

    /// Sampai waktu keluar, atau sampai sekarang bila masih di pondok; jam dibulatkan ke bawah.
    pub fn lama_tinggal(&self, sekarang: SystemTime) -> LamaTinggal {
        const DETIK_JAM: u64 = 60 * 60;
        let sampai = self.waktu_keluar.unwrap_or(sekarang);
        let lama = sampai.duration_since(self.waktu_masuk).unwrap_or_default();
        let jam = lama.as_secs() / DETIK_JAM;
        LamaTinggal {
            hari: jam / 24,
            jam: jam % 24,
        }
    }
}

/// Kedatangan seorang santri di sistem, urut waktu masuk dari yang pertama.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RiwayatKedatangan {
    kedatangan: Vec<KedatanganTercatat>,
}

impl RiwayatKedatangan {
    pub fn baru(mut kedatangan: Vec<KedatanganTercatat>) -> Self {
        kedatangan.sort_by_key(|k| k.waktu_masuk);
        Self { kedatangan }
    }

    /// Status kedatangan terakhir: kedatangan sebelumnya ditambah kedatangan di sistem (KED-03).
    pub fn status(&self, sebelumnya: Option<u32>) -> StatusKedatangan {
        self.urutan(sebelumnya, self.kedatangan.len())
    }

    pub fn aktif(&self) -> Option<&KedatanganTercatat> {
        self.kedatangan.iter().find(|k| k.is_aktif())
    }

    /// Terbaru lebih dulu, masing-masing dengan urutannya.
    pub fn terbaru_dulu(
        &self,
        sebelumnya: Option<u32>,
    ) -> Vec<(StatusKedatangan, &KedatanganTercatat)> {
        let urut = self.kedatangan.iter().enumerate();
        urut.rev()
            .map(|(indeks, k)| (self.urutan(sebelumnya, indeks + 1), k))
            .collect()
    }

    fn urutan(&self, sebelumnya: Option<u32>, ke_di_sistem: usize) -> StatusKedatangan {
        let ke = u32::try_from(ke_di_sistem).unwrap_or(u32::MAX);
        StatusKedatangan::dari_urutan(aturan::kedatangan::urutan_kedatangan(sebelumnya, ke))
    }
}

#[cfg(test)]
#[path = "riwayat_tests.rs"]
mod tests;
