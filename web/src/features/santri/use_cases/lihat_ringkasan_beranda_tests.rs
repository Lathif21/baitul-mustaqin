use super::*;
use crate::features::santri::domain::{JenisKelamin, TingkatSebaran};
use crate::features::santri::memori_beranda::{RingkasanBerandaMemori, SantriRingkas};
use crate::features::wilayah::domain::KodeWilayah;

fn tanggal(tahun: i32, bulan: u8, hari: u8) -> Tanggal {
    Tanggal::dari(tahun, bulan, hari).unwrap()
}

fn santri(id: &str, kabkota: &str, didaftarkan: Option<Tanggal>) -> SantriRingkas {
    SantriRingkas {
        id: id.to_owned(),
        kabkota: KodeWilayah::dari(kabkota).unwrap(),
        kecamatan: format!("Kecamatan {kabkota}"),
        jenis_kelamin: JenisKelamin::L,
        didaftarkan,
        is_lengkap: true,
    }
}

/// Dua santri baru di Kab. Malang (Desember dan November 2026), satu santri baru di Kota Malang
/// (2025), dan satu data lama perempuan yang belum lengkap di Kab. Malang.
fn repositori() -> RingkasanBerandaMemori {
    let mut lama = santri("lama", "3507", None);
    lama.jenis_kelamin = JenisKelamin::P;
    lama.is_lengkap = false;
    RingkasanBerandaMemori {
        santri: vec![
            santri("desember", "3507", Some(tanggal(2026, 12, 1))),
            santri("november", "3507", Some(tanggal(2026, 11, 30))),
            santri("kota", "3573", Some(tanggal(2025, 3, 4))),
            lama,
        ],
    }
}

fn dpd_malang() -> CakupanWilayah {
    CakupanWilayah::Kabkota(KodeWilayah::dari("3507").unwrap())
}

async fn ringkasan(tahun: Option<i32>, cakupan: &CakupanWilayah) -> RingkasanBeranda {
    let permintaan = PermintaanBeranda {
        hari_ini: tanggal(2026, 12, 12),
        tahun,
    };
    LihatRingkasanBeranda::new(&repositori())
        .jalankan(&permintaan, cakupan)
        .await
        .unwrap()
}

mod d_68_ringkasan_beranda {
    use super::*;

    #[tokio::test]
    async fn angka_dan_pendaftaran_bulan_ini_dibatasi_cakupan() {
        let ringkasan = ringkasan(None, &dpd_malang()).await;

        assert_eq!(ringkasan.angka.total, 3);
        assert_eq!((ringkasan.angka.putra, ringkasan.angka.putri), (2, 1));
        assert_eq!(ringkasan.angka.belum_lengkap, 1);
        assert_eq!(ringkasan.didaftarkan_bulan_ini, 1);
        assert_eq!(ringkasan.didaftarkan_bulan_lalu, 1);
    }

    #[tokio::test]
    async fn grafik_memakai_tahun_yang_dipilih() {
        let ringkasan = ringkasan(Some(2025), &CakupanWilayah::Semua).await;

        assert_eq!(ringkasan.tahun_grafik.pilihan, vec![2026, 2025]);
        assert_eq!(ringkasan.tahun_grafik.terpilih, 2025);
        assert_eq!(ringkasan.pendaftaran_per_bulan[2], 1);
    }

    #[tokio::test]
    async fn pilihan_tahun_dpd_hanya_dari_santri_baru_wilayahnya() {
        let ringkasan = ringkasan(Some(2025), &dpd_malang()).await;

        assert_eq!(ringkasan.tahun_grafik.pilihan, vec![2026]);
        assert_eq!(ringkasan.tahun_grafik.terpilih, 2026);
        assert_eq!(ringkasan.pendaftaran_per_bulan[10..], [1, 1]);
    }

    #[tokio::test]
    async fn dpd_melihat_sebaran_per_kecamatan_dan_santri_baru_wilayahnya() {
        let ringkasan = ringkasan(None, &dpd_malang()).await;

        assert_eq!(ringkasan.tingkat_sebaran, TingkatSebaran::Kecamatan);
        assert_eq!(ringkasan.sebaran.len(), 1);
        let terakhir: Vec<_> = ringkasan
            .santri_baru_terakhir
            .iter()
            .map(|s| &s.id)
            .collect();
        assert_eq!(terakhir, ["desember", "november"]);
    }
}
