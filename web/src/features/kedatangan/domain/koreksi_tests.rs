use std::time::{Duration, SystemTime};

use super::*;

/// 1 Desember 2026 00.00 UTC ditambah sekian menit.
fn menit(n: u64) -> SystemTime {
    SystemTime::UNIX_EPOCH + Duration::from_secs(1_796_083_200 + n * 60)
}

fn kedatangan(keluar: Option<SystemTime>) -> KedatanganUntukKoreksi {
    KedatanganUntukKoreksi {
        id: "k-1".to_owned(),
        santri_id: "s-1".to_owned(),
        nama_santri: "Santri Contoh".to_owned(),
        nomor_santri: Some("3507260000011".to_owned()),
        waktu_masuk: menit(0),
        waktu_keluar: keluar,
    }
}

fn waktu(masuk: SystemTime, keluar: Option<SystemTime>) -> WaktuKedatangan {
    WaktuKedatangan { masuk, keluar }
}

const SEKARANG: u64 = 100_000;

mod ked_04_perubahan_waktu {
    use super::*;

    #[test]
    fn setiap_kolom_yang_berubah_menjadi_satu_koreksi() {
        let lama = kedatangan(Some(menit(600)));

        let perubahan = lama
            .perubahan(&waktu(menit(30), Some(menit(900))), menit(SEKARANG))
            .unwrap();

        assert_eq!(
            perubahan,
            [
                PerubahanWaktu {
                    kolom: KolomKoreksi::WaktuMasuk,
                    lama: menit(0),
                    baru: menit(30),
                },
                PerubahanWaktu {
                    kolom: KolomKoreksi::WaktuKeluar,
                    lama: menit(600),
                    baru: menit(900),
                },
            ]
        );
    }

    #[test]
    fn kolom_yang_tidak_berubah_tidak_dicatat() {
        let lama = kedatangan(Some(menit(600)));

        let perubahan = lama
            .perubahan(&waktu(menit(0), Some(menit(700))), menit(SEKARANG))
            .unwrap();

        assert_eq!(perubahan.len(), 1);
        assert_eq!(perubahan[0].kolom, KolomKoreksi::WaktuKeluar);
    }

    #[test]
    fn detik_dibuang_sebelum_dibandingkan() {
        let lama = kedatangan(None);
        let masuk = menit(0) + Duration::from_secs(59);

        let hasil = lama.perubahan(&waktu(masuk, None), menit(SEKARANG));

        assert_eq!(hasil.unwrap_err(), GagalKoreksi::TidakAdaPerubahan);
    }

    #[test]
    fn waktu_keluar_tidak_boleh_sebelum_atau_sama_dengan_waktu_masuk() {
        let lama = kedatangan(Some(menit(600)));

        let sama = lama.perubahan(&waktu(menit(600), Some(menit(600))), menit(SEKARANG));
        let sebelum = lama.perubahan(&waktu(menit(0), Some(menit(0))), menit(SEKARANG));

        assert_eq!(sama.unwrap_err(), GagalKoreksi::KeluarSebelumMasuk);
        assert_eq!(sebelum.unwrap_err(), GagalKoreksi::KeluarSebelumMasuk);
    }

    #[test]
    fn waktu_tidak_boleh_di_masa_depan() {
        let lama = kedatangan(Some(menit(600)));

        let hasil = lama.perubahan(&waktu(menit(0), Some(menit(SEKARANG + 1))), menit(SEKARANG));

        assert_eq!(hasil.unwrap_err(), GagalKoreksi::DiMasaDepan);
    }

    #[test]
    fn kedatangan_aktif_tidak_bisa_diberi_waktu_keluar() {
        let lama = kedatangan(None);

        let hasil = lama.perubahan(&waktu(menit(0), Some(menit(600))), menit(SEKARANG));

        assert_eq!(hasil.unwrap_err(), GagalKoreksi::KedatanganAktif);
    }

    #[test]
    fn waktu_keluar_yang_sudah_ada_tidak_bisa_dikosongkan() {
        let lama = kedatangan(Some(menit(600)));

        let hasil = lama.perubahan(&waktu(menit(0), None), menit(SEKARANG));

        assert_eq!(hasil.unwrap_err(), GagalKoreksi::KeluarWajib);
    }

    #[test]
    fn kode_kesalahan_stabil() {
        let kode = [
            GagalKoreksi::KeluarSebelumMasuk,
            GagalKoreksi::DiMasaDepan,
            GagalKoreksi::KedatanganAktif,
            GagalKoreksi::KeluarWajib,
            GagalKoreksi::TidakAdaPerubahan,
        ]
        .map(|galat| galat.kode());

        assert_eq!(
            kode,
            [
                "waktu_keluar_sebelum_masuk",
                "waktu_di_masa_depan",
                "kedatangan_masih_aktif",
                "waktu_keluar_wajib",
                "koreksi_tanpa_perubahan",
            ]
        );
    }
}

mod ked_04_alasan_koreksi {
    use super::*;

    #[test]
    fn alasan_disimpan_tanpa_spasi_di_tepi() {
        let alasan = AlasanKoreksi::baru("  Salah jam di pos. ").unwrap();

        assert_eq!(alasan.teks(), "Salah jam di pos.");
    }

    #[test]
    fn alasan_kosong_ditolak() {
        assert_eq!(
            AlasanKoreksi::baru("  ").unwrap_err(),
            AlasanTidakSah::Kosong
        );
    }

    #[test]
    fn alasan_paling_panjang_500_karakter() {
        let pas = "é".repeat(ALASAN_KOREKSI_MAKS);
        let lebih = "a".repeat(ALASAN_KOREKSI_MAKS + 1);

        assert!(AlasanKoreksi::baru(&pas).is_ok());
        assert_eq!(
            AlasanKoreksi::baru(&lebih).unwrap_err(),
            AlasanTidakSah::TerlaluPanjang
        );
    }

    #[test]
    fn kode_kesalahan_stabil() {
        assert_eq!(AlasanTidakSah::Kosong.kode(), "alasan_koreksi_kosong");
        assert_eq!(
            AlasanTidakSah::TerlaluPanjang.kode(),
            "alasan_koreksi_terlalu_panjang"
        );
    }

    #[test]
    fn debug_tidak_menampilkan_alasan_dan_nama() {
        let alasan = AlasanKoreksi::baru("Nama tertulis di sini").unwrap();

        assert!(!format!("{alasan:?}").contains("Nama"));
        assert!(!format!("{:?}", kedatangan(None)).contains("Santri Contoh"));
    }
}
