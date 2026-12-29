use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::routing::Routing;
use laravel::{Application, inertia, model};

use crate::features::akun::infrastructure::Pengguna;
use crate::http::middleware::HandleInertiaRequests;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_config(|config, _| {
            // D-51: sesi web berakhir setelah 12 jam tanpa aktivitas.
            config.session.lifetime = 12.hours().into();
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<Pengguna>>();
        })
        .with_routing(|routing, _| daftarkan_rute(routing))
        .with_middleware(|middleware, _| {
            // Proxy HTTPS di mesin yang sama (Tailscale Serve di staging, reverse proxy di VPS)
            // mengirim X-Forwarded-Proto; tanpa ini URL dan redirect memakai http://.
            middleware.trust_proxies(["127.0.0.1", "::1"]);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

/// Rute web dengan sesi, dan API khusus aplikasi pos di `/api/pos/` dengan token perangkat (D-76).
fn daftarkan_rute(routing: &mut Routing) {
    routing
        .web(routes::web::routes)
        .api(routes::api::routes)
        .api_prefix("/api/pos")
        .health("/up");
}

pub fn create() -> Application {
    configure().create()
}
