use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Aplikasi baru untuk tes, membaca `.env.testing` atau `.env` dengan pengganti di bawah.
pub fn create() -> Application {
    configure().create()
}

/// Setiap tes meminjam salinan bernomor dari database `DATABASE_URL` (misalnya
/// `baitul_mustaqin_1`), dimigrasi sekali lalu di-rollback di akhir tiap tes.
pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("CACHE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SESSION_DRIVER", "memory"),
        ])
        .refresh_database()
}
