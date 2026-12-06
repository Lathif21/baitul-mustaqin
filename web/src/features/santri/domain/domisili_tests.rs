use super::*;

fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
    Tanggal::dari(tahun, bulan, hari).unwrap()
}

fn domisili_sejak(sejak: Tanggal) -> DomisiliTerkini {
    DomisiliTerkini {
        id: "domisili-1".to_owned(),
        kode_kabkota: KodeWilayah::dari("3507").unwrap(),
        berlaku_sejak: sejak,
    }
}

mod san_04_tanggal_pindah {
    use super::*;

    #[test]
    fn domisili_lama_berakhir_sehari_sebelum_tanggal_pindah() {
        let lama = domisili_sejak(tanggal(2025, 1, 10));

        let akhir = akhir_domisili_lama(&lama, tanggal(2026, 12, 1), tanggal(2026, 12, 6));

        assert_eq!(akhir, Ok(tanggal(2026, 11, 30)));
    }

    #[test]
    fn boleh_pindah_hari_ini() {
        let lama = domisili_sejak(tanggal(2025, 1, 10));
        let hari_ini = tanggal(2026, 12, 6);

        assert_eq!(
            akhir_domisili_lama(&lama, hari_ini, hari_ini),
            Ok(tanggal(2026, 12, 5))
        );
    }

    #[test]
    fn menolak_tanggal_pindah_setelah_hari_ini() {
        let lama = domisili_sejak(tanggal(2025, 1, 10));

        let akhir = akhir_domisili_lama(&lama, tanggal(2026, 12, 7), tanggal(2026, 12, 6));

        assert_eq!(akhir, Err(TanggalPindahTidakSah::DiMasaDepan));
        assert_eq!(
            TanggalPindahTidakSah::DiMasaDepan.kode(),
            "tanggal_pindah_di_masa_depan"
        );
    }

    #[test]
    fn menolak_tanggal_pindah_yang_tidak_setelah_domisili_lama_berlaku() {
        let sejak = tanggal(2026, 12, 1);
        let lama = domisili_sejak(sejak);

        let akhir = akhir_domisili_lama(&lama, sejak, tanggal(2026, 12, 6));

        assert_eq!(akhir, Err(TanggalPindahTidakSah::TidakSetelahDomisiliLama));
        assert_eq!(
            TanggalPindahTidakSah::TidakSetelahDomisiliLama.kode(),
            "tanggal_pindah_sebelum_domisili_lama"
        );
    }
}
