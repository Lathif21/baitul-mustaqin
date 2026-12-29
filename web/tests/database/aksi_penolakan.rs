//! OFF-02, D-78, D-79: setiap kode penolakan aksi perangkat punya contoh di `fixtures/aksi/`, aksi
//! yang ditolak tidak mengubah data dan tersimpan untuk ditinjau, dan satu aksi yang ditolak tidak
//! menghentikan aksi lain dalam kiriman yang sama.

use std::collections::BTreeSet;

use app::bersama::KodeKesalahan;
use app::features::sinkron::domain::Penolakan;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::aksi_perangkat::{cocokkan, contoh, kirim};
use crate::aksi_scan::{Siap, contoh_bernama, siapkan};
use crate::bantuan::buat_admin;
use crate::sebelumnya_aksi::{Pencatat, siapkan as siapkan_sebelumnya};

const JENIS_AKSI: [&str; 4] = ["umum", "jenis_barang_baru", "scan_masuk", "scan_keluar"];
const JENIS_OLEH_ADMIN: [&str; 3] = ["jenis_barang_baru", "scan_masuk", "scan_keluar"];

fn kode_di_fixture() -> laravel::Result<BTreeSet<String>> {
    let mut kode = BTreeSet::new();
    for jenis in JENIS_AKSI {
        for satu in contoh(jenis)? {
            if let Some(satu_kode) = satu["hasil"]["kode"].as_str() {
                kode.insert(satu_kode.to_owned());
            }
        }
    }
    Ok(kode)
}

#[test]
fn off_02_setiap_kode_penolakan_punya_contoh_di_fixture() -> laravel::Result<()> {
    let ada = kode_di_fixture()?;

    let tanpa_contoh: Vec<_> = Penolakan::SEMUA
        .iter()
        .map(KodeKesalahan::kode)
        .filter(|kode| !ada.contains(*kode))
        .collect();

    assert!(
        tanpa_contoh.is_empty(),
        "kode tanpa contoh: {tanpa_contoh:?}"
    );
    Ok(())
}

#[test]
fn off_02_fixture_hanya_memakai_kode_penolakan_yang_dikenal_server() -> laravel::Result<()> {
    let asing: Vec<_> = kode_di_fixture()?
        .into_iter()
        .filter(|kode| Penolakan::dari_kode(kode).is_none())
        .collect();

    assert!(asing.is_empty(), "kode tidak dikenal: {asing:?}");
    Ok(())
}

/// Keadaan data yang boleh diubah aksi pos, sebagai satu teks agar mudah dibandingkan.
async fn keadaan_data() -> laravel::Result<Option<String>> {
    db::query!(
        "SELECT concat_ws('|',
                (SELECT count(*) FROM kedatangan),
                (SELECT count(*) FROM kedatangan WHERE waktu_keluar IS NULL),
                (SELECT string_agg(coalesce(alasan_keluar_awal, '-'), ',' ORDER BY id)
                 FROM kedatangan),
                (SELECT count(*) FROM penitipan),
                (SELECT count(*) FROM penitipan WHERE diambil_at IS NULL),
                (SELECT count(*) FROM barang_titipan),
                (SELECT count(*) FROM jenis_barang),
                (SELECT count(*) FROM jenis_barang_alias),
                (SELECT string_agg(status, ',' ORDER BY id) FROM izin),
                (SELECT count(*) FROM log_aktivitas WHERE sumber = 'pos'))"
    )
    .scalar()
    .await
}

/// Status dan alasan tolak yang tersimpan untuk aksi itu.
async fn tersimpan(aksi_id: &str) -> laravel::Result<Option<String>> {
    db::query!(
        "SELECT status || ':' || coalesce(alasan_tolak, '-')
         FROM aksi_perangkat WHERE id = {aksi_id}::uuid"
    )
    .scalar()
    .await
}

fn aksi_admin(satu: &Value, siap: &Siap) -> Value {
    let mut aksi = satu["aksi"].clone();
    aksi["pengguna_id"] = Value::String(siap.admin.id.to_string());
    aksi
}

async fn siapkan_contoh(siap: &Siap, satu: &Value) -> laravel::Result<()> {
    let admin = siap.admin.id.to_string();
    let oleh = Pencatat {
        admin: &admin,
        perangkat: &siap.perangkat,
    };
    siapkan_sebelumnya(&satu["sebelumnya"], &oleh).await
}

/// Siapkan data contoh yang ditolak, kirim, lalu pastikan data tidak berubah dan aksi tersimpan.
async fn periksa_penolakan(app: &Application, siap: &Siap, satu: &Value) -> laravel::Result<()> {
    siapkan_contoh(siap, satu).await?;
    let sebelum = keadaan_data().await?;

    let jawaban = kirim(app, &siap.token, vec![aksi_admin(satu, siap)]).await;

    cocokkan(&jawaban, satu);
    let nama = satu["nama"].as_str().unwrap_or_default();
    let sesudah = keadaan_data().await?;
    assert_eq!(sesudah, sebelum, "contoh {nama} mengubah data");
    let kode = satu["hasil"]["kode"].as_str().unwrap_or_default();
    let aksi_id = satu["aksi"]["id"].as_str().unwrap_or_default();
    let diharapkan = Some(format!("ditolak:{kode}"));
    assert_eq!(tersimpan(aksi_id).await?, diharapkan, "contoh {nama}");
    Ok(())
}

#[laravel::test]
async fn off_02_aksi_yang_ditolak_tidak_mengubah_data_dan_disimpan_untuk_ditinjau(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    for jenis in JENIS_OLEH_ADMIN {
        for satu in contoh(jenis)? {
            if satu["hasil"]["status"] == "ditolak" {
                periksa_penolakan(&app, &siap, &satu).await?;
            }
        }
    }
    Ok(())
}

#[laravel::test]
async fn off_02_aksi_dari_admin_nonaktif_ditolak(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let cuti = buat_admin("admin.cuti").await?;
    app.post(format!("/akun/{}/nonaktifkan", cuti.id))
        .acting_as(&siap.admin)
        .await
        .assert_redirect();
    let mut aksi = contoh("jenis_barang_baru")?.remove(0)["aksi"].clone();
    aksi["pengguna_id"] = Value::String(cuti.id.to_string());

    kirim(&app, &siap.token, vec![aksi])
        .await
        .assert_json_path("hasil.0.status", "ditolak")
        .assert_json_path("hasil.0.kode", "pengguna_tidak_berwenang");

    let jenis: Option<i64> = db::query!("SELECT count(*) FROM jenis_barang")
        .scalar()
        .await?;
    assert_eq!(jenis, Some(0));
    Ok(())
}

#[laravel::test]
async fn off_02_aksi_yang_ditolak_tidak_menghentikan_aksi_berikutnya_dalam_kiriman(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let ditolak = contoh_bernama("jenis_barang_baru", "nama_kosong_ditolak")?;
    let diterima = contoh_bernama("jenis_barang_baru", "nama_baru_dibuat_dengan_id_perangkat")?;
    let kiriman = vec![aksi_admin(&ditolak, &siap), aksi_admin(&diterima, &siap)];

    let jawaban = kirim(&app, &siap.token, kiriman).await;

    jawaban.assert_ok();
    jawaban.assert_json_count_at("hasil", 2);
    let hasil = jawaban.json()["hasil"].clone();
    for (urutan, satu) in [&ditolak, &diterima].into_iter().enumerate() {
        let mut diharapkan = satu["hasil"].clone();
        diharapkan["id"] = satu["aksi"]["id"].clone();
        assert_eq!(hasil[urutan], diharapkan, "urutan {urutan}");
    }
    Ok(())
}
