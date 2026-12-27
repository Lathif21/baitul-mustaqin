use super::*;
use crate::santri::domain::RingkasanSantri;
use crate::tes::selesaikan;

/// Repositori palsu berisi sejumlah santri yang semuanya cocok.
struct SantriCocok(usize);

impl RepositoriSantri for SantriCocok {
    async fn cari(
        &self,
        _kata: &KataKunciSantri,
        batas: usize,
    ) -> Result<Vec<RingkasanSantri>, GalatPenyimpanan> {
        let santri = (0..self.0.min(batas)).map(|urutan| RingkasanSantri {
            id: format!("s{urutan}"),
            nomor_santri: None,
            nama: "Santri Uji".to_owned(),
            jenis_kelamin: "L".to_owned(),
            tanggal_lahir: None,
            is_penitipan_aktif: false,
        });
        Ok(santri.collect())
    }
}

fn cari(jumlah_cocok: usize) -> HasilCari {
    let kata = KataKunciSantri::Nomor("2612063507001".to_owned());
    selesaikan(CariSantri::new(SantriCocok(jumlah_cocok)).jalankan(&kata)).unwrap()
}

mod san_03_batas_hasil {
    use super::*;

    #[test]
    fn lima_puluh_santri_tampil_semua() {
        let hasil = cari(50);

        assert_eq!((hasil.santri.len(), hasil.ada_lainnya), (50, false));
    }

    #[test]
    fn lebih_dari_lima_puluh_dipotong_dan_ditandai() {
        let hasil = cari(80);

        assert_eq!((hasil.santri.len(), hasil.ada_lainnya), (50, true));
    }
}
