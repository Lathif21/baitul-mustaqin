use std::time::Duration;

use laravel::db::{self, AnyRow};
use laravel::inertia::AssertablePage;
use laravel::testing::prelude::*;

use app::bersama::Tanggal;
use app::features::akun::infrastructure::Pengguna;
use app::features::akun::use_cases::JenisAkun;
use app::features::wilayah::domain::KodeWilayah;
use app::waktu::{ke_date, sekarang};

use crate::bantuan::{PASSWORD, buat_admin, buat_akun, siapkan_kabkota};

/// Umur yang sama dengan baris `400 days` dari `sisipkan_log`.
const EMPAT_RATUS_HARI: Duration = Duration::from_secs(400 * 24 * 60 * 60);

/// Satu entri log sebagai teks agar mudah dibandingkan.
#[derive(Debug, PartialEq, Eq)]
struct Entri {
    aksi: String,
    pengguna: Option<String>,
    entitas: Option<String>,
    alasan: Option<String>,
}

fn entri(aksi: &str, pengguna: Option<&Pengguna>, entitas: Option<&Pengguna>) -> Entri {
    Entri {
        aksi: aksi.to_owned(),
        pengguna: pengguna.map(|satu| satu.id.to_string()),
        entitas: entitas.map(|satu| satu.id.to_string()),
        alasan: None,
    }
}

async fn entri_log(aksi_awal: &str) -> laravel::Result<Vec<Entri>> {
    let pola = format!("{aksi_awal}%");
    let baris = db::query!(
        "SELECT aksi, pengguna_id::text AS pengguna, entitas_id::text AS entitas, alasan
         FROM log_aktivitas WHERE aksi LIKE {pola} ORDER BY waktu, id"
    )
    .select()
    .await?;
    baris.iter().map(baca_entri).collect()
}

fn baca_entri(baris: &AnyRow) -> laravel::Result<Entri> {
    Ok(Entri {
        aksi: baris.try_get("aksi")?,
        pengguna: baris.try_get("pengguna")?,
        entitas: baris.try_get("entitas")?,
        alasan: baris.try_get("alasan")?,
    })
}

async fn coba_masuk(app: &Application, username: &str, password: &str) {
    app.post("/masuk")
        .form([("username", username), ("password", password)])
        .await;
}

#[laravel::test]
async fn log_01_login_gagal_menunjuk_akun_lalu_login_berhasil_atas_nama_akun(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;

    coba_masuk(&app, "admin", "password-salah").await;
    coba_masuk(&app, "tidak-ada", PASSWORD).await;
    coba_masuk(&app, "admin", PASSWORD).await;

    let gagal = Entri {
        alasan: Some("kredensial_salah".to_owned()),
        ..entri("login_gagal", None, Some(&admin))
    };
    let tanpa_akun = Entri {
        alasan: Some("kredensial_salah".to_owned()),
        ..entri("login_gagal", None, None)
    };
    let berhasil = entri("login_berhasil", Some(&admin), None);
    assert_eq!(entri_log("login").await?, [gagal, tanpa_akun, berhasil]);
    Ok(())
}

async fn ubah_akun_lain(app: &Application, admin: &Pengguna, lain: &Pengguna) {
    let jalur = format!("/akun/{}", lain.id);
    app.post(format!("{jalur}/nonaktifkan"))
        .acting_as(admin)
        .await;
    app.post(format!("{jalur}/aktifkan")).acting_as(admin).await;
    let password = [
        ("password", "password-baru-1"),
        ("password_confirmation", "password-baru-1"),
    ];
    app.put(format!("{jalur}/password"))
        .acting_as(admin)
        .form(password)
        .await;
}

#[laravel::test]
async fn log_01_perubahan_akun_tercatat_atas_nama_admin(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;
    let lain = buat_admin("admin-2").await?;

    ubah_akun_lain(&app, &admin, &lain).await;

    let harapan = ["akun_dinonaktifkan", "akun_diaktifkan", "password_direset"]
        .map(|aksi| entri(aksi, Some(&admin), Some(&lain)));
    assert_eq!(entri_log("%").await?[2..], harapan);
    Ok(())
}

#[laravel::test]
async fn log_01_akun_baru_dari_formulir_tercatat_dengan_id_akun_baru(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;
    siapkan_kabkota().await?;
    let isian = [
        ("username", "dpd-malang"),
        ("nama_tampilan", "DPD Malang"),
        ("role", "dpd"),
        ("kode_kabkota", "3507"),
        ("password", "password-baru-1"),
        ("password_confirmation", "password-baru-1"),
    ];

    app.post("/akun").acting_as(&admin).form(isian).await;

    let baru = Pengguna::first_where(Pengguna::username.eq("dpd-malang"))
        .await?
        .or_abort(404)?;
    let dari_formulir = entri("akun_dibuat", Some(&admin), Some(&baru));
    let dibuat = entri_log("akun_dibuat").await?;
    assert_eq!(dibuat.last(), Some(&dari_formulir));
    Ok(())
}

#[laravel::test]
async fn log_01_username_yang_dicoba_tidak_pernah_disimpan(
    app: Application,
) -> laravel::Result<()> {
    buat_admin("admin").await?;

    coba_masuk(&app, "username-rahasia", PASSWORD).await;

    let tersimpan: Option<i64> = db::query!(
        "SELECT count(*) FROM log_aktivitas
         WHERE concat_ws(' ', aksi, entitas, alasan, sumber) LIKE '%username-rahasia%'"
    )
    .scalar()
    .await?;
    assert_eq!(tersimpan, Some(0));
    Ok(())
}

async fn sisipkan_log(umur: &str, aksi: &str) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO log_aktivitas (id, waktu, aksi, sumber, created_at)
         VALUES (gen_random_uuid(), now() - {umur}::interval, {aksi}, 'web', now())"
    )
    .insert()
    .await?;
    Ok(())
}

#[laravel::test]
async fn log_03_menghapus_entri_lebih_dari_6_bulan_dan_menyimpan_yang_lebih_baru(
    _app: Application,
) -> laravel::Result<()> {
    sisipkan_log("6 months 1 day", "login_gagal").await?;
    sisipkan_log("5 months 28 days", "login_berhasil").await?;

    app::console::log::hapus_log_kedaluwarsa().await?;
    app::console::log::hapus_log_kedaluwarsa().await?;

    let sisa = entri_log("login").await?;
    assert_eq!(
        sisa.iter()
            .map(|satu| satu.aksi.as_str())
            .collect::<Vec<_>>(),
        ["login_berhasil"]
    );
    Ok(())
}

#[laravel::test]
async fn log_03_database_menolak_entri_yang_tidak_lengkap(
    _app: Application,
) -> laravel::Result<()> {
    let tanpa_id_entitas = db::query!(
        "INSERT INTO log_aktivitas (id, waktu, aksi, entitas, sumber, created_at)
         VALUES (gen_random_uuid(), now(), 'akun_dibuat', 'pengguna', 'web', now())"
    )
    .insert()
    .await;
    let perangkat_di_web = db::query!(
        "INSERT INTO log_aktivitas (id, waktu, aksi, sumber, perangkat_id, created_at)
         VALUES (gen_random_uuid(), now(), 'login_berhasil', 'web', gen_random_uuid(), now())"
    )
    .insert()
    .await;

    assert!(tanpa_id_entitas.is_err_and(|galat| db::is_check_violation(&galat)));
    assert!(perangkat_di_web.is_err_and(|galat| db::is_check_violation(&galat)));
    Ok(())
}

async fn halaman_log(app: &Application, admin: &Pengguna, query: &str) -> AssertablePage {
    app.get(format!("/log?{query}"))
        .acting_as(admin)
        .await
        .assert_inertia()
}

#[laravel::test]
async fn log_04_admin_menyaring_log_per_aksi_dan_pengguna(app: Application) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;
    coba_masuk(&app, "admin", "password-salah").await;
    sisipkan_log("400 days", "login_berhasil").await?;

    halaman_log(&app, &admin, "aksi=login_gagal")
        .await
        .component("log/Daftar")
        .has_count("baris", 1)
        .equals("baris.0.usernameEntitas", "admin");
    let pengguna = format!("pengguna={}", admin.id);
    halaman_log(&app, &admin, &pengguna)
        .await
        .has_count("baris", 2);
    Ok(())
}

#[laravel::test]
async fn log_04_admin_menyaring_log_per_rentang_tanggal_wib(
    app: Application,
) -> laravel::Result<()> {
    let admin = buat_admin("admin").await?;
    sisipkan_log("400 days", "login_berhasil").await?;

    // Filter membaca tanggal dalam WIB; tanggal UTC tertinggal sehari pukul 00.00-07.00 WIB.
    let tahun_lalu = ke_date(&Tanggal::wib_pada(sekarang() - EMPAT_RATUS_HARI))?.to_string();
    let rentang = format!("dari={tahun_lalu}&sampai={tahun_lalu}");
    halaman_log(&app, &admin, &rentang)
        .await
        .has_count("baris", 1)
        .equals("baris.0.aksi", "login_berhasil");
    Ok(())
}

#[laravel::test]
async fn log_04_akun_dpd_tidak_bisa_membuka_log(app: Application) -> laravel::Result<()> {
    siapkan_kabkota().await?;
    let kode_kabkota = KodeWilayah::dari("3507")?;
    let dpd = buat_akun("dpd-malang", JenisAkun::Dpd { kode_kabkota }).await?;

    app.get("/log").acting_as(&dpd).await.assert_forbidden();
    Ok(())
}
