//! Santri: pendaftaran dengan domisili dan foto (SAN-01, FOTO-01/02), nomor santri (SAN-02),
//! pencarian (SAN-03), pindah domisili atau koreksi alamat (SAN-04), ringkasan beranda (D-68),
//! dan calon duplikat (SAN-07).

pub mod domain;
pub mod infrastructure;
#[cfg(test)]
pub mod memori;
#[cfg(test)]
pub mod memori_beranda;
#[cfg(test)]
pub mod memori_calon_duplikat;
#[cfg(test)]
pub mod memori_domisili;
#[cfg(test)]
pub mod memori_hapus_santri;
#[cfg(test)]
pub mod memori_kedatangan;
#[cfg(test)]
pub mod memori_kunci_dihapus;
#[cfg(test)]
pub mod memori_lengkapi_nik;
#[cfg(test)]
pub mod memori_santri_lama;
#[cfg(test)]
pub mod memori_ubah_santri;
pub mod use_cases;
