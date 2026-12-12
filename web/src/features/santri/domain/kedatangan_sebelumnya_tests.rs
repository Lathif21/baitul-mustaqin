use super::*;

fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
    Tanggal::dari(tahun, bulan, hari).unwrap()
}

/// Aturan statusnya diuji lewat `fixtures/aturan/status_kedatangan.json`; di sini sambungannya.
mod ked_03_status_kedatangan {
    use super::*;

    #[test]
    fn kedatangan_sebelumnya_belum_diisi_dihitung_nol() {
        assert_eq!(status_dari_sebelumnya(None), StatusKedatangan::BelumPernah);
        assert_eq!(status_dari_sebelumnya(Some(9)), StatusKedatangan::Ke(9));
    }
}

mod op_09_batas_wajar {
    use super::*;

    #[test]
    fn sepuluh_kali_tahun_penuh_ditambah_tahun_berjalan() {
        let batas = batas_wajar(Some(tanggal(2024, 3, 1)), tanggal(2026, 12, 12));
        assert_eq!(batas, Some(30));
    }

    #[test]
    fn tahun_pertama_berbatas_sepuluh() {
        let batas = batas_wajar(Some(tanggal(2025, 12, 13)), tanggal(2026, 12, 12));
        assert_eq!(batas, Some(10));
    }

    #[test]
    fn genap_setahun_dihitung_tahun_kedua() {
        let batas = batas_wajar(Some(tanggal(2025, 12, 12)), tanggal(2026, 12, 12));
        assert_eq!(batas, Some(20));
    }

    #[test]
    fn tanggal_masuk_di_masa_depan_tetap_sepuluh() {
        let batas = batas_wajar(Some(tanggal(2027, 1, 1)), tanggal(2026, 12, 12));
        assert_eq!(batas, Some(10));
    }

    #[test]
    fn tanpa_tanggal_masuk_pertama_tidak_ada_batas() {
        assert_eq!(batas_wajar(None, tanggal(2026, 12, 12)), None);
    }
}
