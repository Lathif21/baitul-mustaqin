//! Fake port jumlah kedatangan sebelumnya di memori untuk tes unit use case (SAN-06).

use std::collections::HashMap;
use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;

use super::domain::RepositoriKedatanganSebelumnya;

/// Isian santri seperti di tabel `santri`: jumlah dan penanda `perlu_cek_kedatangan`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KedatanganTersimpan {
    pub jumlah: Option<u32>,
    pub is_perlu_cek: bool,
}

#[derive(Default)]
pub struct KedatanganSebelumnyaMemori {
    santri: Mutex<HashMap<String, KedatanganTersimpan>>,
}

impl KedatanganSebelumnyaMemori {
    pub fn dengan_santri(santri_id: &str, tersimpan: KedatanganTersimpan) -> Self {
        let santri = HashMap::from([(santri_id.to_owned(), tersimpan)]);
        Self {
            santri: Mutex::new(santri),
        }
    }

    pub fn tersimpan(&self, santri_id: &str) -> Option<KedatanganTersimpan> {
        self.santri.lock().unwrap().get(santri_id).copied()
    }
}

impl RepositoriKedatanganSebelumnya for &KedatanganSebelumnyaMemori {
    async fn simpan(&self, santri_id: &str, jumlah: Option<u32>) -> Result<bool, GalatPenyimpanan> {
        let mut santri = self.santri.lock().unwrap();
        let Some(tersimpan) = santri.get_mut(santri_id) else {
            return Ok(false);
        };
        *tersimpan = KedatanganTersimpan {
            jumlah,
            is_perlu_cek: false,
        };
        Ok(true)
    }
}
