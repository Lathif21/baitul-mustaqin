use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

/// PostgreSQL; alamat lengkap (termasuk password) hanya dari `DATABASE_URL` di `.env`.
#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "postgres",
            ConnectionConfig::new("postgres://baitul_mustaqin@127.0.0.1/baitul_mustaqin"),
        )
        .apply_env(env);

    database
}
