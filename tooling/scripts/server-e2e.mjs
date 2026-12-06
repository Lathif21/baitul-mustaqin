// Menjalankan web untuk tes end-to-end dengan database PostgreSQL sendiri (baitul_mustaqin_e2e),
// dikosongkan dan dimigrasi ulang tiap kali. Host, user, dan password dibaca Laravel dari web/.env.
import { spawn, spawnSync } from 'node:child_process';
import { resolve } from 'node:path';

const port = process.argv[2] ?? '8010';
const folderWeb = resolve(import.meta.dirname, '..', '..', 'web');

const env = {
    ...process.env,
    APP_ENV: 'testing',
    DB_CONNECTION: 'pgsql',
    DB_DATABASE: process.env.DB_DATABASE_E2E ?? 'baitul_mustaqin_e2e',
};

const migrasi = spawnSync('php', ['artisan', 'migrate:fresh', '--force'], {
    cwd: folderWeb,
    env,
    stdio: 'inherit',
});
if (migrasi.status !== 0) {
    process.exit(migrasi.status ?? 1);
}

spawn('php', ['artisan', 'serve', '--host=127.0.0.1', `--port=${port}`], {
    cwd: folderWeb,
    env,
    stdio: 'inherit',
});
