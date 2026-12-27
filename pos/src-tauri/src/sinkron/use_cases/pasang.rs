//! Pemasangan perangkat (D-93): token diperiksa ke server lebih dulu, baru disimpan di Windows
//! Credential Manager bersama alamat server. Tarik penuh pertama dijalankan sesudahnya.

use crate::sinkron::domain::{GagalSinkron, PengaturanPerangkat, Perangkat};
use crate::sinkron::port::{BrankasToken, PenyimpananPengaturan, ServerSinkron};

/// Alamat server dan token yang diketik Admin di layar pasang.
pub struct IsianPasang {
    pub alamat_server: String,
    pub token: String,
}

pub struct PasangPerangkat<'a, S, L, B> {
    server: &'a S,
    lokal: &'a L,
    brankas: &'a B,
}

impl<'a, S, L, B> PasangPerangkat<'a, S, L, B>
where
    S: ServerSinkron + Sync,
    L: PenyimpananPengaturan + Sync,
    B: BrankasToken + Sync,
{
    pub fn new(server: &'a S, lokal: &'a L, brankas: &'a B) -> Self {
        Self {
            server,
            lokal,
            brankas,
        }
    }

    /// Token baru untuk perangkat yang sama boleh (token dicabut lalu dibuat ulang); token
    /// perangkat lain ditolak agar data lokal dua perangkat tidak tercampur.
    pub async fn jalankan(&self, isian: &IsianPasang) -> Result<Perangkat, GagalSinkron> {
        let perangkat = self.server.perangkat().await?;
        let lama = self.lokal.baca_pengaturan().await?;
        if lama
            .as_ref()
            .is_some_and(|lama| lama.perangkat.id != perangkat.id)
        {
            return Err(GagalSinkron::PerangkatBerbeda);
        }
        self.brankas.simpan_token(&isian.token)?;
        let pengaturan = PengaturanPerangkat {
            alamat_server: isian.alamat_server.clone(),
            perangkat: perangkat.clone(),
            sinkron_terakhir_at: lama.and_then(|lama| lama.sinkron_terakhir_at),
        };
        self.lokal.simpan_pengaturan(&pengaturan).await?;
        Ok(perangkat)
    }
}
