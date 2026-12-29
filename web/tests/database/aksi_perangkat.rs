//! OFF-02, TTP-01, D-78: aplikasi pos mengirim aksi perangkat. Setiap contoh di
//! `fixtures/aksi/` dikirim dan harus memberi hasil yang tertulis di sana.

use laravel::db;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::bantuan::{buat_admin, siapkan_kabkota};
use crate::pendaftaran_santri::buat_dpd;
use crate::perangkat::daftarkan as daftarkan_perangkat;

/// Token perangkat, ID Admin aktif, dan ID akun DPD untuk mengganti `pengguna_id` di fixture.
struct Siap {
    token: String,
    perangkat: String,
    admin: String,
    dpd: String,
}

async fn siapkan(app: &Application) -> laravel::Result<Siap> {
    siapkan_kabkota().await?;
    let admin = buat_admin("admin.pos").await?;
    let perangkat = daftarkan_perangkat(app, &admin).await?;
    let dpd = buat_dpd("dpd.malang", "3507").await?;
    Ok(Siap {
        token: perangkat.token,
        perangkat: perangkat.id,
        admin: admin.id.to_string(),
        dpd: dpd.id.to_string(),
    })
}

pub fn contoh(nama: &str) -> laravel::Result<Vec<Value>> {
    let jalur = format!(
        "{}/../fixtures/aksi/{nama}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let isi: Value = serde_json::from_str(&std::fs::read_to_string(jalur)?)?;
    Ok(isi["contoh"].as_array().cloned().unwrap_or_default())
}

/// Aksi dari contoh dengan `pengguna_id` sesuai kolom `pengguna`.
fn aksi_untuk(contoh: &Value, siap: &Siap) -> Value {
    let mut aksi = contoh["aksi"].clone();
    let pengguna = match contoh["pengguna"].as_str() {
        Some("admin") => siap.admin.clone(),
        Some("dpd") => siap.dpd.clone(),
        _ => aksi["pengguna_id"].as_str().unwrap_or_default().to_owned(),
    };
    aksi["pengguna_id"] = Value::String(pengguna);
    aksi
}

/// Data contoh sebelumnya dihapus, lalu jenis barang yang diminta contoh ini disiapkan.
async fn siapkan_sebelumnya(contoh: &Value) -> laravel::Result<()> {
    db::query!("DELETE FROM jenis_barang_alias")
        .delete()
        .await?;
    db::query!("DELETE FROM jenis_barang").delete().await?;
    let jenis = contoh["sebelumnya"]["jenis_barang"].as_array().cloned();
    for satu in jenis.unwrap_or_default() {
        let (id, nama) = (satu["id"].as_str(), satu["nama"].as_str());
        db::query!(
            "INSERT INTO jenis_barang (id, nama, created_at, updated_at)
             VALUES ({id}::uuid, {nama}, now() - interval '1 hour', now() - interval '1 hour')"
        )
        .insert()
        .await?;
    }
    Ok(())
}

pub async fn kirim(app: &Application, token: &str, aksi: Vec<Value>) -> TestResponse {
    let kiriman = json!({ "aksi": aksi });
    app.post("/api/pos/aksi").token(token).json(kiriman).await
}

/// Hasil satu contoh sama dengan yang tertulis di fixture.
pub fn cocokkan(jawaban: &TestResponse, contoh: &Value) {
    let mut diharapkan = contoh["hasil"].clone();
    diharapkan["id"] = contoh["aksi"]["id"].clone();
    let nama = contoh["nama"].as_str().unwrap_or_default();
    assert_eq!(jawaban.json()["hasil"][0], diharapkan, "contoh {nama}");
}

async fn jumlah_aksi() -> laravel::Result<i64> {
    let jumlah: Option<i64> = db::query!("SELECT count(*) FROM aksi_perangkat")
        .scalar()
        .await?;
    Ok(jumlah.unwrap_or_default())
}

async fn jumlah_jenis_barang() -> laravel::Result<i64> {
    let jumlah: Option<i64> = db::query!("SELECT count(*) FROM jenis_barang")
        .scalar()
        .await?;
    Ok(jumlah.unwrap_or_default())
}

#[laravel::test]
async fn ttp_01_setiap_contoh_jenis_barang_baru_sesuai_fixture(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    for satu in contoh("jenis_barang_baru")? {
        siapkan_sebelumnya(&satu).await?;

        let jawaban = kirim(&app, &siap.token, vec![aksi_untuk(&satu, &siap)]).await;

        jawaban.assert_ok();
        cocokkan(&jawaban, &satu);
    }
    Ok(())
}

#[laravel::test]
async fn off_02_setiap_contoh_penolakan_umum_sesuai_fixture(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    for satu in contoh("umum")? {
        let jawaban = kirim(&app, &siap.token, vec![aksi_untuk(&satu, &siap)]).await;

        cocokkan(&jawaban, &satu);
    }
    assert_eq!(jumlah_aksi().await?, 4);
    assert_eq!(jumlah_jenis_barang().await?, 0);
    Ok(())
}

#[laravel::test]
async fn off_02_aksi_yang_sama_dua_kali_tidak_membuat_data_ganda(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let pertama = contoh("jenis_barang_baru")?.remove(0);
    let aksi = aksi_untuk(&pertama, &siap);

    kirim(&app, &siap.token, vec![aksi.clone()])
        .await
        .assert_ok();
    let ulang = kirim(&app, &siap.token, vec![aksi]).await;

    cocokkan(&ulang, &pertama);
    assert_eq!(jumlah_aksi().await?, 1);
    assert_eq!(jumlah_jenis_barang().await?, 1);
    let log: Option<i64> = db::query!("SELECT count(*) FROM log_aktivitas WHERE sumber = 'pos'")
        .scalar()
        .await?;
    assert_eq!(log, Some(1));
    Ok(())
}

#[laravel::test]
async fn log_02_aksi_pos_dicatat_dengan_waktu_dan_perangkatnya(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let pertama = contoh("jenis_barang_baru")?.remove(0);

    kirim(&app, &siap.token, vec![aksi_untuk(&pertama, &siap)]).await;

    let (perangkat, admin) = (&siap.perangkat, &siap.admin);
    let cocok: Option<bool> = db::query!(
        "SELECT waktu = '2026-12-13T01:15:00Z' AND perangkat_id::text = {perangkat}
                AND pengguna_id::text = {admin} AND aksi = 'jenis_barang_dibuat'
         FROM log_aktivitas WHERE sumber = 'pos'"
    )
    .scalar()
    .await?;
    assert_eq!(cocok, Some(true));
    Ok(())
}

#[laravel::test]
async fn ttp_01_id_yang_digabung_ditarik_pos_sebagai_alias(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let gabung = contoh("jenis_barang_baru")?.remove(1);
    siapkan_sebelumnya(&gabung).await?;
    kirim(&app, &siap.token, vec![aksi_untuk(&gabung, &siap)]).await;
    db::query!("UPDATE jenis_barang_alias SET updated_at = now() - interval '1 hour'")
        .update()
        .await?;

    app.get("/api/pos/tarik/jenis_barang_alias")
        .token(&siap.token)
        .await
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.id", "0193f3a0-0000-7000-8000-000000000102")
        .assert_json_path(
            "data.0.jenis_barang_id",
            "0193f3a0-0000-7000-8000-000000000201",
        );
    Ok(())
}

#[laravel::test]
async fn off_02_kiriman_yang_tidak_bisa_dibaca_ditolak_utuh(
    app: Application,
) -> laravel::Result<()> {
    let siap = siapkan(&app).await?;
    let pertama = contoh("jenis_barang_baru")?.remove(0);
    let mut waktu_salah = aksi_untuk(&pertama, &siap);
    waktu_salah["terjadi_at"] = json!("13-12-2026 08:15");

    let terlalu_banyak = vec![aksi_untuk(&pertama, &siap); 51];
    for kiriman in [vec![waktu_salah], terlalu_banyak, Vec::new()] {
        kirim(&app, &siap.token, kiriman)
            .await
            .assert_status(422)
            .assert_json_path("kode", "kiriman_tidak_sah");
    }
    assert_eq!(jumlah_aksi().await?, 0);
    Ok(())
}

#[laravel::test]
async fn off_02_kirim_aksi_tanpa_token_ditolak(app: Application) -> laravel::Result<()> {
    app.post("/api/pos/aksi")
        .json(json!({ "aksi": [] }))
        .await
        .assert_unauthorized();
    Ok(())
}
