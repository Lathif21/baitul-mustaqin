use super::*;
use crate::tes::selesaikan;

/// Salinan lokal palsu: santri dengan nomor tertentu saja.
struct SalinanLokal(Vec<RingkasanSantri>);

impl RepositoriSantri for SalinanLokal {
    async fn cari(
        &self,
        kata: &KataKunciSantri,
        _batas: usize,
    ) -> Result<Vec<RingkasanSantri>, GalatPenyimpanan> {
        let KataKunciSantri::Nomor(nomor) = kata else {
            return Ok(Vec::new());
        };
        let cocok = self
            .0
            .iter()
            .filter(|s| s.nomor_santri.as_deref() == Some(nomor.as_str()));
        Ok(cocok.cloned().collect())
    }
}

fn santri_uji() -> RingkasanSantri {
    RingkasanSantri {
        id: "s1".to_owned(),
        nomor_santri: Some("2612063507001".to_owned()),
        nama: "Santri Uji".to_owned(),
        jenis_kelamin: "L".to_owned(),
        tanggal_lahir: Some("2001-01-20".to_owned()),
        is_penitipan_aktif: false,
    }
}

fn pindai(isi: &str) -> HasilScan {
    let pindai = Pindai::new(SalinanLokal(vec![santri_uji()]));
    selesaikan(pindai.jalankan(isi)).unwrap()
}

mod ui_01_scan {
    use super::*;

    #[test]
    fn kartu_santri_di_salinan_lokal_menampilkan_santrinya() {
        assert_eq!(
            pindai("2612063507001\r\n"),
            HasilScan::KartuSantri {
                santri: santri_uji()
            }
        );
    }

    #[test]
    fn tanda_terima_diteruskan_dengan_kodenya() {
        let harapan = HasilScan::TandaTerima {
            kode: "AB12".to_owned(),
        };

        assert_eq!(pindai("TT-AB12"), harapan);
    }

    #[test]
    fn isi_lain_tidak_dikenal() {
        assert_eq!(pindai("https://contoh"), HasilScan::TidakDikenal);
    }

    #[test]
    fn hasil_dikirim_ke_tampilan_dengan_kode_jenis() {
        let json = serde_json::to_string(&pindai("TT-X1")).unwrap();

        assert_eq!(json, r#"{"jenis":"tanda_terima","kode":"X1"}"#);
    }
}

mod off_04_santri_belum_tersinkron {
    use super::*;

    #[test]
    fn nomor_santri_yang_tidak_ada_di_salinan_lokal_ditolak() {
        assert_eq!(pindai("2612063507999"), HasilScan::DataBelumTersinkron);
    }
}
