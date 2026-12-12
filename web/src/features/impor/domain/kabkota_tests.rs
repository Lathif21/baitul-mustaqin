use super::*;

fn kabkota(kode: &str, nama: &str) -> Kabkota {
    Kabkota {
        kode: KodeWilayah::dari(kode).unwrap(),
        nama: nama.to_owned(),
        nama_provinsi: "Jawa Timur".to_owned(),
    }
}

/// Potongan data Kemendagri: Malang ada sebagai kabupaten dan kota, Surabaya hanya kota.
fn daftar() -> Vec<Kabkota> {
    vec![
        kabkota("3505", "Kabupaten Blitar"),
        kabkota("3507", "Kabupaten Malang"),
        kabkota("3510", "Kabupaten Banyuwangi"),
        kabkota("3572", "Kota Blitar"),
        kabkota("3573", "Kota Malang"),
        kabkota("3578", "Kota Surabaya"),
        kabkota("3579", "Kota Batu"),
        kabkota("3101", "Kabupaten Administrasi Kepulauan Seribu"),
        kabkota("3171", "Kota Administrasi Jakarta Selatan"),
    ]
}

fn cocok(teks: &str) -> Option<String> {
    let kunci = kunci_kabkota(teks)?;
    cocokkan_pasti(&kunci, &daftar()).map(|kode| kode.nilai().to_owned())
}

mod imp_03_kunci_teks {
    use super::*;

    #[test]
    fn huruf_besar_tanda_baca_menjadi_spasi_dan_spasi_dirapikan() {
        assert_eq!(kunci_kabkota(" Kab.Malang ").as_deref(), Some("KAB MALANG"));
        assert_eq!(kunci_kabkota("kota  batu").as_deref(), Some("KOTA BATU"));
    }

    #[test]
    fn teks_tanpa_huruf_atau_angka_tidak_punya_kunci() {
        assert_eq!(kunci_kabkota(" - . "), None);
        assert_eq!(kunci_kabkota(""), None);
    }
}

mod imp_03_kecocokan_pasti {
    use super::*;

    #[test]
    fn awalan_kabupaten_atau_kota_menentukan_pilihan() {
        assert_eq!(cocok("KAB. MALANG").as_deref(), Some("3507"));
        assert_eq!(cocok("Kabupaten Malang").as_deref(), Some("3507"));
        assert_eq!(cocok("KOTA MALANG").as_deref(), Some("3573"));
        assert_eq!(cocok("Kodya Malang").as_deref(), Some("3573"));
        assert_eq!(cocok("kotamadya blitar").as_deref(), Some("3572"));
    }

    #[test]
    fn tanpa_awalan_satu_kandidat_langsung_cocok() {
        assert_eq!(cocok("BANYUWANGI").as_deref(), Some("3510"));
        assert_eq!(cocok("Surabaya").as_deref(), Some("3578"));
    }

    #[test]
    fn tanpa_awalan_dengan_kabupaten_dan_kota_memilih_kabupaten() {
        assert_eq!(cocok("MALANG").as_deref(), Some("3507"));
        assert_eq!(cocok("blitar").as_deref(), Some("3505"));
    }

    #[test]
    fn kata_administrasi_diabaikan() {
        assert_eq!(cocok("JAKARTA SELATAN").as_deref(), Some("3171"));
        assert_eq!(cocok("Kab. Kepulauan Seribu").as_deref(), Some("3101"));
    }

    #[test]
    fn salah_ketik_atau_jenis_yang_tidak_ada_tidak_cocok() {
        assert_eq!(cocok("KAB MALNG"), None);
        assert_eq!(cocok("KAB. SURABAYA"), None);
        assert_eq!(cocok("KOTA BANYUWANGI"), None);
    }
}

mod imp_03_saran_terdekat {
    use super::*;

    fn saran(teks: &str) -> Vec<String> {
        let kunci = kunci_kabkota(teks).unwrap();
        let daftar = daftar();
        saran_terdekat(&kunci, &daftar)
            .into_iter()
            .map(|satu| satu.nama.clone())
            .collect()
    }

    #[test]
    fn tiga_kab_kota_paling_mirip_urut_kemiripan() {
        let hasil = saran("KAB MALNG");
        assert_eq!(hasil.len(), 3);
        assert_eq!(hasil[0], "Kabupaten Malang");
        assert_eq!(hasil[1], "Kota Malang");
    }

    #[test]
    fn jenis_yang_tertulis_didahulukan() {
        assert_eq!(saran("KOTA MALNG")[0], "Kota Malang");
    }
}
