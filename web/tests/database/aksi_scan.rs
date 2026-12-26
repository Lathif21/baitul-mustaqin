//! KED-01, KED-02, TTP-01, TTP-03, TTP-05, OP-01, D-79: aplikasi pos mengirim scan masuk dan scan
//! keluar. Setiap contoh di `fixtures/aksi/scan_masuk.json` dan `scan_keluar.json` dikirim dan
//! harus memberi hasil yang tertulis di sana.

use app::features::akun::infrastructure::Pengguna;
use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::aksi_perangkat::{cocokkan, contoh, kirim};
use crate::bantuan::{buat_admin, siapkan_kabkota};
use crate::pendaftaran_santri::buat_dpd;
use crate::perangkat::daftarkan as daftarkan_perangkat;
use crate::sebelumnya_aksi::{Pencatat, siapkan as siapkan_sebelumnya};

pub struct Siap {
    pub token: String,
    pub perangkat: String,
    pub admin: Pengguna,
}

/// Jam aplikasi satu jam setelah semua contoh terjadi, sehingga jeda cursor tarik sudah lewat.
pub async fn siapkan(app: &Application) -> laravel::Result<Siap> {
    app.travel_to("2026-12-13T02:30:00Z".parse::<Timestamp>()?);
    siapkan_kabkota().await?;
    let admin = buat_admin("admin.pos").await?;
    buat_dpd("dpd.malang", "3507").await?;
    let perangkat = daftarkan_perangkat(app, &admin).await?;
    Ok(Siap {
        token: perangkat.token,
        perangkat: perangkat.id,
        admin,
    })
}

/// Siapkan data contoh, lalu kirim aksinya atas nama Admin aktif.
pub async fn jalankan(
    app: &Application,
    siap: &Siap,
    satu: &Value,
) -> laravel::Result<TestResponse> {
    let admin = siap.admin.id.to_string();
    let oleh = Pencatat {
        admin: &admin,
        perangkat: &siap.perangkat,
    };
    siapkan_sebelumnya(&satu["sebelumnya"], &oleh).await?;
    let mut aksi = satu["aksi"].clone();
    aksi["pengguna_id"] = Value::String(admin);
    Ok(kirim(app, &siap.token, vec![aksi]).await)
}

pub fn contoh_bernama(jenis: &str, nama: &str) -> laravel::Result<Value> {
    let semua = contoh(jenis)?;
    let satu = semua.into_iter().find(|satu| satu["nama"] == nama);
    satu.ok_or_else(|| laravel::Error::msg("contoh tidak ada di fixture"))
}

/// Aksi contoh dengan Admin tes sebagai pengguna, tanpa menyiapkan data lagi.
fn aksi_admin(satu: &Value, siap: &Siap) -> Value {
    let mut aksi = satu["aksi"].clone();
    aksi["pengguna_id"] = Value::String(siap.admin.id.to_string());
    aksi
}

/// Aksi dan alasan log dari pos, berurutan.
async fn log_pos() -> laravel::Result<Vec<(String, Option<String>)>> {
    let baris =
        db::query!("SELECT aksi, alasan FROM log_aktivitas WHERE sumber = 'pos' ORDER BY id")
            .select()
            .await?;
    let baca = |satu: &db::AnyRow| -> laravel::Result<_> {
        Ok((satu.try_get("aksi")?, satu.try_get("alasan")?))
    };
    baris.iter().map(baca).collect()
}

fn tanpa_alasan(aksi: &[&str]) -> Vec<(String, Option<String>)> {
    aksi.iter().map(|aksi| ((*aksi).to_owned(), None)).collect()
}

#[laravel::test]
async fn ked_01_setiap_contoh_scan_masuk_sesuai_fixture(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    for satu in contoh("scan_masuk")? {
        let jawaban = jalankan(&app, &siap, &satu).await?;

        jawaban.assert_ok();
        cocokkan(&jawaban, &satu);
    }
    Ok(())
}

#[laravel::test]
async fn ked_02_setiap_contoh_scan_keluar_sesuai_fixture(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    for satu in contoh("scan_keluar")? {
        let jawaban = jalankan(&app, &siap, &satu).await?;

        jawaban.assert_ok();
        cocokkan(&jawaban, &satu);
    }
    Ok(())
}

#[laravel::test]
async fn ked_01_scan_masuk_menulis_kedatangan_penitipan_dan_memakai_izin(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let satu = contoh_bernama(
        "scan_masuk",
        "diterima_dengan_penitipan_dan_jenis_barang_alias",
    )?;

    jalankan(&app, &siap, &satu).await?;

    assert_eq!(masuk_tercatat_lengkap().await?, Some(true));
    assert_eq!(
        log_pos().await?,
        tanpa_alasan(&["scan_masuk", "barang_dititipkan"])
    );
    Ok(())
}

/// Masuk pada awal menit dengan domisili terkini, izin dipakai, dan dua barang memakai ID server.
async fn masuk_tercatat_lengkap() -> laravel::Result<Option<bool>> {
    db::query!(
        "SELECT k.waktu_masuk = '2026-12-13T01:15:00Z' AND k.domisili_id = d.id
                AND i.status = 'dipakai'
                AND (SELECT count(*) FROM barang_titipan b JOIN penitipan p ON p.id = b.penitipan_id
                     WHERE p.kedatangan_id = k.id
                       AND b.jenis_barang_id = '0193f3a0-0000-7000-8000-000000000901') = 2
         FROM kedatangan k JOIN domisili d ON d.santri_id = k.santri_id
         JOIN izin i ON i.id = k.izin_id"
    )
    .scalar()
    .await
}

#[laravel::test]
async fn off_02_scan_masuk_yang_sama_dua_kali_hanya_satu_kedatangan(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let satu = contoh_bernama(
        "scan_masuk",
        "diterima_dengan_penitipan_dan_jenis_barang_alias",
    )?;
    jalankan(&app, &siap, &satu).await?;

    let ulang = kirim(&app, &siap.token, vec![aksi_admin(&satu, &siap)]).await;

    cocokkan(&ulang, &satu);
    let jumlah: Option<i64> =
        db::query!("SELECT (SELECT count(*) FROM kedatangan) + (SELECT count(*) FROM penitipan)")
            .scalar()
            .await?;
    assert_eq!(jumlah, Some(2));
    Ok(())
}

#[laravel::test]
async fn op_01_keluar_awal_menyimpan_alasan_dan_log_hanya_kodenya(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let satu = contoh_bernama(
        "scan_keluar",
        "keluar_sebelum_seminggu_dengan_alasan_diterima",
    )?;

    jalankan(&app, &siap, &satu).await?;

    let alasan: Option<String> = db::query!("SELECT alasan_keluar_awal FROM kedatangan")
        .scalar()
        .await?;
    assert_eq!(alasan.as_deref(), Some("Orang tua sakit"));
    let kode = Some("keluar_sebelum_seminggu".to_owned());
    assert_eq!(log_pos().await?, [("scan_keluar".to_owned(), kode)]);
    Ok(())
}

#[laravel::test]
async fn d_28_pengambilan_dengan_kartu_santri_dicatat_tanpa_tanda_terima(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let nama = "diterima_dengan_kartu_santri_saat_tanda_terima_hilang";
    let satu = contoh_bernama("scan_keluar", nama)?;

    jalankan(&app, &siap, &satu).await?;

    let log = log_pos().await?;
    let tanpa = Some("tanpa_tanda_terima".to_owned());
    assert_eq!(
        log,
        [
            ("scan_keluar".to_owned(), None),
            ("barang_diambil".to_owned(), tanpa)
        ]
    );
    Ok(())
}

#[laravel::test]
async fn ttp_05_loker_terisi_saat_masuk_lalu_kosong_saat_keluar(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let masuk = contoh_bernama(
        "scan_masuk",
        "diterima_dengan_penitipan_dan_jenis_barang_alias",
    )?;
    jalankan(&app, &siap, &masuk).await?;
    status_loker(&app, &siap, 1).await;
    let keluar = contoh_bernama("scan_keluar", "diterima_dengan_pengambilan_tanda_terima")?;
    let mut aksi = aksi_admin(&keluar, &siap);
    aksi["terjadi_at"] = Value::from("2026-12-13T09:00:00+07:00");
    aksi["isi"]["alasan_keluar_awal"] = Value::from("Salah kamar");

    kirim(&app, &siap.token, vec![aksi])
        .await
        .assert_json_path("hasil.0.status", "diterima");

    status_loker(&app, &siap, 0).await;
    Ok(())
}

async fn status_loker(app: &Application, siap: &Siap, penitipan_aktif: u32) {
    app.get("/loker")
        .acting_as(&siap.admin)
        .await
        .assert_inertia()
        .equals("loker.0.kode", "PA-901")
        .equals("loker.0.penitipanAktif", penitipan_aktif);
}

#[laravel::test]
async fn off_03_kedatangan_dan_penitipan_baru_ditarik_pos(app: Application) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let satu = contoh_bernama(
        "scan_masuk",
        "diterima_dengan_penitipan_dan_jenis_barang_alias",
    )?;
    jalankan(&app, &siap, &satu).await?;
    app.travel_to("2026-12-13T03:30:00Z".parse::<Timestamp>()?);

    tarik(&app, &siap, "kedatangan")
        .await
        .assert_json_path("data.0.id", "0193f3a0-0000-7000-8000-000000000a01")
        .assert_json_missing_path("data.0.alasan_keluar_awal");
    tarik(&app, &siap, "penitipan")
        .await
        .assert_json_count_at("data.0.barang", 2);
    tarik(&app, &siap, "santri")
        .await
        .assert_json_path("data.0.jumlah_kedatangan_sistem", 1);
    Ok(())
}

async fn tarik(app: &Application, siap: &Siap, tabel: &str) -> TestResponse {
    app.get(format!("/api/pos/tarik/{tabel}"))
        .token(&siap.token)
        .await
}
