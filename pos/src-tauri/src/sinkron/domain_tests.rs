use serde_json::json;

use super::*;

mod off_03_tarik {
    use super::*;

    #[test]
    fn induk_ditarik_sebelum_tabel_yang_merujuknya() {
        let urutan = TabelTarik::URUTAN.map(TabelTarik::nama);
        let posisi = |nama: &str| urutan.iter().position(|satu| *satu == nama);
        assert!(posisi("santri") < posisi("izin"));
        assert!(posisi("kamar") < posisi("kedatangan"));
        assert!(posisi("kedatangan") < posisi("penitipan"));
        assert!(posisi("jenis_barang") < posisi("jenis_barang_alias"));
        assert!(posisi("jenis_barang_alias") < posisi("penitipan"));
    }

    #[test]
    fn nama_tabel_sama_dengan_api_tarik() {
        let nama = TabelTarik::URUTAN.map(TabelTarik::nama);
        assert_eq!(
            nama,
            [
                "santri",
                "kamar",
                "loker",
                "jenis_barang",
                "jenis_barang_alias",
                "izin",
                "kedatangan",
                "penitipan"
            ]
        );
    }
}

mod off_02_aksi_ditolak {
    use super::*;

    #[test]
    fn santri_terdampak_dibaca_dari_isi_aksi() {
        let isi = json!({ "santri_id": "0193f3a0-0000-7000-8000-000000000501" });
        assert_eq!(
            santri_aksi(&isi),
            Some("0193f3a0-0000-7000-8000-000000000501")
        );
        assert_eq!(santri_aksi(&json!({ "nama": "Buku" })), None);
    }
}
