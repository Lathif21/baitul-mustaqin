//! Cursor tarik data: `updated_at` (mikrodetik sejak epoch) dan ID baris terakhir yang sudah
//! diterima perangkat. ID ikut agar baris dengan `updated_at` sama tidak terlewat (OFF-03).

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cursor {
    mikrodetik: i64,
    id: String,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("cursor tidak sah")]
pub struct CursorTidakSah;

impl Cursor {
    pub fn baru(mikrodetik: i64, id: &str) -> Self {
        Self {
            mikrodetik,
            id: id.to_owned(),
        }
    }

    /// Teks dari perangkat: `<mikrodetik>_<uuid>`.
    pub fn dari_teks(teks: &str) -> Result<Self, CursorTidakSah> {
        let (angka, id) = teks.split_once('_').ok_or(CursorTidakSah)?;
        let mikrodetik = angka.parse::<i64>().map_err(|_| CursorTidakSah)?;
        if mikrodetik < 0 || !is_uuid(id) {
            return Err(CursorTidakSah);
        }
        Ok(Self::baru(mikrodetik, id))
    }

    pub fn teks(&self) -> String {
        format!("{}_{}", self.mikrodetik, self.id)
    }

    pub fn mikrodetik(&self) -> i64 {
        self.mikrodetik
    }

    pub fn id(&self) -> &str {
        &self.id
    }
}

/// Bentuk UUID 8-4-4-4-12 heksadesimal; isinya diperiksa lagi oleh PostgreSQL.
fn is_uuid(teks: &str) -> bool {
    let bagian: Vec<&str> = teks.split('-').collect();
    let panjang: Vec<usize> = bagian.iter().map(|satu| satu.len()).collect();
    panjang == [8, 4, 4, 4, 12]
        && bagian
            .iter()
            .all(|satu| satu.chars().all(|huruf| huruf.is_ascii_hexdigit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    mod off_03_cursor_tarik {
        use super::*;

        const ID: &str = "0193a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b";

        #[test]
        fn cursor_bisa_dibaca_kembali_dari_teksnya() {
            let cursor = Cursor::baru(1_765_600_000_123_456, ID);

            assert_eq!(Cursor::dari_teks(&cursor.teks()), Ok(cursor));
        }

        #[test]
        fn teks_tanpa_pemisah_atau_angka_ditolak() {
            assert_eq!(Cursor::dari_teks(ID), Err(CursorTidakSah));
            assert_eq!(Cursor::dari_teks(&format!("abc_{ID}")), Err(CursorTidakSah));
            assert_eq!(Cursor::dari_teks(&format!("-1_{ID}")), Err(CursorTidakSah));
        }

        #[test]
        fn id_yang_bukan_uuid_ditolak() {
            assert_eq!(Cursor::dari_teks("10_bukan-uuid"), Err(CursorTidakSah));
            assert_eq!(Cursor::dari_teks("10_'; DROP TABLE x"), Err(CursorTidakSah));
        }
    }
}
