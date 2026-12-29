use super::*;

fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
    Tanggal::dari(tahun, bulan, hari).unwrap()
}

fn hari_ini() -> Tanggal {
    tanggal(2026, 12, 12)
}

fn teks(isi: &str) -> Sel {
    Sel::Teks(isi.to_owned())
}

/// Enam kolom depan yang urutannya tetap, berisi data karangan.
fn kolom_depan() -> Vec<Sel> {
    vec![
        teks("A-0012"),
        teks("Ahmad Karangan"),
        teks("L"),
        teks("Malang"),
        teks("12-03-1999"),
        teks("KAB. MALANG"),
    ]
}

fn baris(ekor: Vec<Sel>) -> Vec<Sel> {
    let mut sel = kolom_depan();
    sel.extend(ekor);
    sel
}

fn baca(sel: &[Sel]) -> Result<Option<BarisLama>, AlasanGagal> {
    baca_baris(sel, hari_ini())
}

mod imp_01_kolom_depan {
    use super::*;

    #[test]
    fn enam_kolom_depan_dibaca_sesuai_urutan() {
        let lama = baca(&baris(vec![])).unwrap().unwrap();
        assert_eq!(lama.nomor_lama.as_deref(), Some("A-0012"));
        assert_eq!(lama.nama, "Ahmad Karangan");
        assert_eq!(lama.jenis_kelamin.as_deref(), Some("L"));
        assert_eq!(lama.tempat_lahir.as_deref(), Some("Malang"));
        assert_eq!(lama.tanggal_lahir.as_deref(), Some("12-03-1999"));
        assert_eq!(lama.kabkota.as_deref(), Some("KAB. MALANG"));
    }

    #[test]
    fn teks_dirapikan_dan_sel_kosong_menjadi_tidak_ada() {
        let mut sel = kolom_depan();
        sel[1] = teks("  Ahmad   Karangan ");
        sel[3] = Sel::Kosong;
        sel[4] = Sel::Angka(1999.0);
        let lama = baca(&sel).unwrap().unwrap();
        assert_eq!(lama.nama, "Ahmad Karangan");
        assert_eq!(lama.tempat_lahir, None);
        assert_eq!(lama.tanggal_lahir.as_deref(), Some("1999"));
    }

    #[test]
    fn tanggal_lahir_berupa_sel_tanggal_ditulis_iso() {
        let mut sel = kolom_depan();
        sel[4] = Sel::Tanggal(tanggal(1999, 3, 12));
        let lama = baca(&sel).unwrap().unwrap();
        assert_eq!(lama.tanggal_lahir.as_deref(), Some("1999-03-12"));
    }

    #[test]
    fn baris_kosong_dilewati() {
        assert_eq!(baca(&[Sel::Kosong, teks("  ")]), Ok(None));
    }

    #[test]
    fn baris_tanpa_nama_gagal() {
        let mut sel = kolom_depan();
        sel[1] = Sel::Kosong;
        assert_eq!(baca(&sel), Err(AlasanGagal::TanpaNama));
    }
}

mod imp_01_kolom_bergeser {
    use super::*;

    fn ekor_lengkap() -> Vec<Sel> {
        vec![
            teks("15032010"),
            Sel::Angka(4.0),
            teks("ktp"),
            teks("3507011203990001"),
        ]
    }

    #[test]
    fn empat_isian_ekor_dikenali_dari_polanya() {
        let lama = baca(&baris(ekor_lengkap())).unwrap().unwrap();
        assert_eq!(lama.tanggal_masuk, Some(tanggal(2010, 3, 15)));
        assert_eq!(lama.jumlah_kedatangan, Some(4));
        assert_eq!(lama.jenis_identitas.as_deref(), Some("KTP"));
        assert_eq!(lama.nomor_identitas.as_deref(), Some("3507011203990001"));
    }

    #[test]
    fn posisi_bergeser_dan_sel_sisipan_tidak_mengubah_hasil() {
        let mut ekor = vec![Sel::Kosong, teks("Jl. Karangan 1")];
        ekor.extend(ekor_lengkap().into_iter().rev());
        let lama = baca(&baris(ekor)).unwrap().unwrap();
        assert_eq!(lama.tanggal_masuk, Some(tanggal(2010, 3, 15)));
        assert_eq!(lama.jumlah_kedatangan, Some(4));
        assert_eq!(lama.nomor_identitas.as_deref(), Some("3507011203990001"));
    }

    #[test]
    fn tanggal_masuk_bisa_tahun_dulu_atau_sel_tanggal() {
        let tahun_dulu = baca(&baris(vec![teks("20100315")])).unwrap().unwrap();
        let sel_tanggal = baca(&baris(vec![Sel::Tanggal(tanggal(2010, 3, 15))]));
        assert_eq!(tahun_dulu.tanggal_masuk, Some(tanggal(2010, 3, 15)));
        assert_eq!(
            sel_tanggal.unwrap().unwrap().tanggal_masuk,
            Some(tanggal(2010, 3, 15))
        );
    }

    #[test]
    fn tanggal_di_luar_1980_sampai_hari_ini_bukan_tanggal_masuk() {
        let lama = baca(&baris(vec![teks("15031979")])).unwrap().unwrap();
        assert_eq!(lama.tanggal_masuk, None);
        assert_eq!(lama.nomor_identitas.as_deref(), Some("15031979"));
    }

    #[test]
    fn isian_yang_muncul_dua_kali_gagal() {
        let ekor = vec![Sel::Angka(4.0), teks("7")];
        assert_eq!(
            baca(&baris(ekor)),
            Err(AlasanGagal::IsianGanda(IsianEkor::JumlahKedatangan))
        );
    }

    #[test]
    fn ekor_kosong_berarti_belum_diisi() {
        let lama = baca(&baris(vec![])).unwrap().unwrap();
        assert_eq!(lama.tanggal_masuk, None);
        assert_eq!(lama.jumlah_kedatangan, None);
    }
}

mod imp_01_kode_alasan {
    use super::*;

    #[test]
    fn kode_alasan_stabil() {
        assert_eq!(AlasanGagal::TanpaNama.kode(), "baris_tanpa_nama");
        let ganda = AlasanGagal::IsianGanda(IsianEkor::NomorIdentitas);
        assert_eq!(ganda.kode(), "isian_ganda_nomor_identitas");
    }
}
