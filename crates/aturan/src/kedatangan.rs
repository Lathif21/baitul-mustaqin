//! Urutan dan status kedatangan (D-05, KED-03).

/// Kedatangan bernomor sampai ke-10; mulai ke-11 "Sering" (D-05).
const KEDATANGAN_BERNOMOR_TERAKHIR: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusKedatangan {
    BelumPernah,
    /// Kedatangan ke-1 sampai ke-10.
    Ke(u8),
    Sering,
}

impl StatusKedatangan {
    pub fn dari_urutan(urutan: u32) -> Self {
        match u8::try_from(urutan) {
            Ok(0) => Self::BelumPernah,
            Ok(ke) if urutan <= KEDATANGAN_BERNOMOR_TERAKHIR => Self::Ke(ke),
            Ok(_) | Err(_) => Self::Sering,
        }
    }
}

/// Urutan kedatangan ke-n di sistem setelah kedatangan sebelumnya; "belum diisi" dihitung 0.
pub fn urutan_kedatangan(sebelumnya: Option<u32>, ke_di_sistem: u32) -> u32 {
    sebelumnya.unwrap_or(0).saturating_add(ke_di_sistem)
}
