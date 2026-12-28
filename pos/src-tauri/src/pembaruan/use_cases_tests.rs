use std::sync::Mutex;

use super::*;
use crate::pembaruan::domain::{InfoPembaruan, Penyinkron, SumberPembaruan};
use crate::tes::selesaikan;

fn info() -> InfoPembaruan {
    InfoPembaruan {
        versi: "0.2.0".into(),
        catatan: "Perbaikan scan".into(),
    }
}

/// Mencatat urutan langkah; `periksa` menjawab sesuai isian tes.
struct Palsu {
    periksa: Result<Option<InfoPembaruan>, GagalPembaruan>,
    pasang: Result<(), GagalPembaruan>,
    langkah: Mutex<Vec<&'static str>>,
}

impl Palsu {
    fn baru(periksa: Result<Option<InfoPembaruan>, GagalPembaruan>) -> Self {
        Self {
            periksa,
            pasang: Ok(()),
            langkah: Mutex::default(),
        }
    }

    fn catat(&self, langkah: &'static str) {
        self.langkah.lock().expect("kunci tes").push(langkah);
    }

    fn langkah(&self) -> Vec<&'static str> {
        self.langkah.lock().expect("kunci tes").clone()
    }
}

impl SumberPembaruan for &Palsu {
    async fn periksa(&self) -> Result<Option<InfoPembaruan>, GagalPembaruan> {
        self.periksa.clone()
    }

    async fn pasang(&self) -> Result<(), GagalPembaruan> {
        self.catat("pasang");
        self.pasang.clone()
    }
}

impl Penyinkron for &Palsu {
    async fn sinkronkan(&self) {
        self.catat("sinkron");
    }
}

mod op_15_periksa_pembaruan {
    use super::*;

    #[test]
    fn menawarkan_versi_baru_dengan_catatannya() {
        let palsu = Palsu::baru(Ok(Some(info())));

        let status = selesaikan(PeriksaPembaruan::new(&palsu).jalankan());

        assert_eq!(status, Ok(StatusPembaruan::Tersedia(info())));
    }

    #[test]
    fn diam_bila_aplikasi_sudah_terbaru() {
        let palsu = Palsu::baru(Ok(None));

        let status = selesaikan(PeriksaPembaruan::new(&palsu).jalankan());

        assert_eq!(status, Ok(StatusPembaruan::Terbaru));
    }

    #[test]
    fn offline_atau_belum_dipasang_tidak_dianggap_galat() {
        for galat in [
            GagalPembaruan::TidakTerjangkau,
            GagalPembaruan::BelumDipasang,
            GagalPembaruan::BukanHttps,
        ] {
            let palsu = Palsu::baru(Err(galat));

            let status = selesaikan(PeriksaPembaruan::new(&palsu).jalankan());

            assert_eq!(status, Ok(StatusPembaruan::TidakDiperiksa));
        }
    }

    #[test]
    fn galat_lain_diteruskan() {
        let palsu = Palsu::baru(Err(GagalPembaruan::Gagal("jawaban rusak".into())));

        let status = selesaikan(PeriksaPembaruan::new(&palsu).jalankan());

        assert_eq!(status, Err(GagalPembaruan::Gagal("jawaban rusak".into())));
    }
}

mod op_15_pasang_pembaruan {
    use super::*;

    #[test]
    fn sinkron_dulu_lalu_memasang() {
        let palsu = Palsu::baru(Ok(Some(info())));

        let hasil = selesaikan(PasangPembaruan::new(&palsu, &palsu).jalankan());

        assert_eq!(hasil, Ok(()));
        assert_eq!(palsu.langkah(), ["sinkron", "pasang"]);
    }

    #[test]
    fn tanda_tangan_tidak_sah_menggagalkan_pemasangan() {
        let mut palsu = Palsu::baru(Ok(Some(info())));
        palsu.pasang = Err(GagalPembaruan::TandaTanganTidakSah);

        let hasil = selesaikan(PasangPembaruan::new(&palsu, &palsu).jalankan());

        assert_eq!(hasil, Err(GagalPembaruan::TandaTanganTidakSah));
    }
}
