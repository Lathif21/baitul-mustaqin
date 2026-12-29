//! Calon duplikat santri (SAN-07, OP-10, D-72): pasangan santri dengan nama + tanggal lahir sama,
//! atau NIK satu santri sama dengan identitas lama santri lain. Tidak pernah digabung otomatis
//! (D-38): Admin memilih santri yang dipertahankan, atau menyatakan bukan duplikat.

use super::RingkasanSantri;

/// Paling banyak pasangan terbuka yang ditampilkan di daftar.
pub const BATAS_DAFTAR_DUPLIKAT: u32 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlasanDuplikat {
    NamaTanggalLahir,
    Nik,
}

impl AlasanDuplikat {
    pub fn kode(self) -> &'static str {
        match self {
            Self::NamaTanggalLahir => "nama_tanggal_lahir",
            Self::Nik => "nik",
        }
    }

    pub fn dari_kode(kode: &str) -> Option<Self> {
        [Self::NamaTanggalLahir, Self::Nik]
            .into_iter()
            .find(|alasan| alasan.kode() == kode)
    }
}

/// Pasangan yang masih terbuka; `santri_a` dan `santri_b` mengikuti urutan penyimpanan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalonDuplikat {
    pub id: String,
    pub alasan: AlasanDuplikat,
    pub santri_a: RingkasanSantri,
    pub santri_b: RingkasanSantri,
}

/// Santri mana yang dipertahankan saat menggabungkan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dipertahankan {
    SantriA,
    SantriB,
}

/// Santri yang dipertahankan dan yang dihapus lunak dari satu pasangan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Penggabungan {
    pub calon_id: String,
    pub dipertahankan_id: String,
    pub dihapus_id: String,
}

impl CalonDuplikat {
    pub fn gabungan(&self, pilihan: Dipertahankan) -> Penggabungan {
        let (dipertahankan, dihapus) = match pilihan {
            Dipertahankan::SantriA => (&self.santri_a, &self.santri_b),
            Dipertahankan::SantriB => (&self.santri_b, &self.santri_a),
        };
        Penggabungan {
            calon_id: self.id.clone(),
            dipertahankan_id: dipertahankan.id.clone(),
            dihapus_id: dihapus.id.clone(),
        }
    }
}

#[cfg(test)]
#[path = "calon_duplikat_tests.rs"]
mod tests;
