use super::*;
use crate::features::santri::domain::JenisKelamin;

fn santri(id: &str) -> RingkasanSantri {
    RingkasanSantri {
        id: id.to_owned(),
        nomor: None,
        nama: "Contoh".to_owned(),
        jenis_kelamin: JenisKelamin::L,
        tanggal_lahir: None,
        nama_kabkota: None,
    }
}

fn pasangan() -> CalonDuplikat {
    CalonDuplikat {
        id: "calon-1".to_owned(),
        alasan: AlasanDuplikat::NamaTanggalLahir,
        santri_a: santri("santri-a"),
        santri_b: santri("santri-b"),
    }
}

mod san_07_calon_duplikat {
    use super::*;

    #[test]
    fn mempertahankan_a_menghapus_b() {
        let gabungan = pasangan().gabungan(Dipertahankan::SantriA);

        assert_eq!(gabungan.calon_id, "calon-1");
        assert_eq!(gabungan.dipertahankan_id, "santri-a");
        assert_eq!(gabungan.dihapus_id, "santri-b");
    }

    #[test]
    fn mempertahankan_b_menghapus_a() {
        let gabungan = pasangan().gabungan(Dipertahankan::SantriB);

        assert_eq!(gabungan.dipertahankan_id, "santri-b");
        assert_eq!(gabungan.dihapus_id, "santri-a");
    }

    #[test]
    fn kode_alasan_bolak_balik() {
        for alasan in [AlasanDuplikat::NamaTanggalLahir, AlasanDuplikat::Nik] {
            assert_eq!(AlasanDuplikat::dari_kode(alasan.kode()), Some(alasan));
        }
        assert_eq!(AlasanDuplikat::dari_kode("lain"), None);
    }
}
