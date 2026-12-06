//! Pencatat log di memori untuk tes unit use case.

use std::sync::Mutex;

use crate::bersama::GalatPenyimpanan;

use super::domain::{EntriLog, PencatatAktivitas};

#[derive(Default)]
pub struct PencatatMemori {
    entri: Mutex<Vec<EntriLog>>,
}

impl PencatatMemori {
    pub fn semua(&self) -> Vec<EntriLog> {
        self.entri.lock().unwrap().clone()
    }
}

impl PencatatAktivitas for &PencatatMemori {
    async fn catat(&self, entri: &EntriLog) -> Result<(), GalatPenyimpanan> {
        self.entri.lock().unwrap().push(entri.clone());
        Ok(())
    }
}
