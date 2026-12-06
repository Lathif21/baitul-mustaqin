use crate::bersama::KodeKesalahan;

/// Batas foto santri (FOTO-02, D-60): rasio 3:4, tinggi paling banyak 800 px, dan paling sedikit
/// 400 px agar wajah tetap jelas di kartu (D-25).
pub const TINGGI_FOTO_MAKS: u32 = 800;
pub const TINGGI_FOTO_MIN: u32 = 400;
/// Pembulatan saat crop di peramban boleh meleset 1 px dari 3:4.
const TOLERANSI_PX: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UkuranGambar {
    pub lebar: u32,
    pub tinggi: u32,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum FotoTidakSah {
    #[error("foto tidak bisa dibaca")]
    TidakTerbaca,
    #[error("foto harus berasio 3:4")]
    Bukan3x4,
    #[error("foto lebih tinggi dari 800 px")]
    TerlaluBesar,
    #[error("foto kurang dari 400 px")]
    TerlaluKecil,
}

impl KodeKesalahan for FotoTidakSah {
    fn kode(&self) -> &'static str {
        match self {
            Self::TidakTerbaca => "foto_tidak_terbaca",
            Self::Bukan3x4 => "foto_bukan_3_4",
            Self::TerlaluBesar => "foto_terlalu_besar",
            Self::TerlaluKecil => "foto_terlalu_kecil",
        }
    }
}

/// Server memeriksa sendiri hasil crop di peramban (FOTO-02).
pub fn periksa_foto(isi: &[u8]) -> Result<UkuranGambar, FotoTidakSah> {
    let ukuran = ukuran_gambar(isi).ok_or(FotoTidakSah::TidakTerbaca)?;
    if ukuran.tinggi > TINGGI_FOTO_MAKS {
        return Err(FotoTidakSah::TerlaluBesar);
    }
    if ukuran.tinggi < TINGGI_FOTO_MIN {
        return Err(FotoTidakSah::TerlaluKecil);
    }
    if (ukuran.lebar * 4).abs_diff(ukuran.tinggi * 3) > TOLERANSI_PX * 4 {
        return Err(FotoTidakSah::Bukan3x4);
    }
    Ok(ukuran)
}

/// Lebar dan tinggi dari header PNG atau JPEG, tanpa pustaka gambar.
pub fn ukuran_gambar(isi: &[u8]) -> Option<UkuranGambar> {
    if isi.starts_with(&[0x89, b'P', b'N', b'G']) {
        return ukuran_png(isi);
    }
    if isi.starts_with(&[0xFF, 0xD8]) {
        return ukuran_jpeg(isi);
    }
    None
}

fn ukuran_png(isi: &[u8]) -> Option<UkuranGambar> {
    if isi.get(12..16)? != b"IHDR" {
        return None;
    }
    Some(UkuranGambar {
        lebar: u32::from_be_bytes(isi.get(16..20)?.try_into().ok()?),
        tinggi: u32::from_be_bytes(isi.get(20..24)?.try_into().ok()?),
    })
}

/// Menelusuri segmen JPEG sampai penanda SOF (C0–CF, kecuali C4, C8, CC) yang memuat ukuran.
fn ukuran_jpeg(isi: &[u8]) -> Option<UkuranGambar> {
    let mut posisi = 2;
    loop {
        if *isi.get(posisi)? != 0xFF {
            return None;
        }
        let penanda = *isi.get(posisi + 1)?;
        if is_penanda_sof(penanda) {
            return Some(UkuranGambar {
                tinggi: u32::from(dua_byte(isi, posisi + 5)?),
                lebar: u32::from(dua_byte(isi, posisi + 7)?),
            });
        }
        posisi += 2 + usize::from(dua_byte(isi, posisi + 2)?);
    }
}

fn is_penanda_sof(penanda: u8) -> bool {
    (0xC0..=0xCF).contains(&penanda) && !matches!(penanda, 0xC4 | 0xC8 | 0xCC)
}

fn dua_byte(isi: &[u8], posisi: usize) -> Option<u16> {
    Some(u16::from_be_bytes(
        isi.get(posisi..posisi + 2)?.try_into().ok()?,
    ))
}

#[cfg(test)]
#[path = "foto_tests.rs"]
mod tests;
