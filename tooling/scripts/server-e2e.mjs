// Menjalankan web untuk tes end-to-end dengan database SQLite terpisah yang dibuat ulang tiap kali.
// Database PostgreSQL menggantikannya di tugas PostgreSQL Langkah 1.
import { spawn, spawnSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { resolve } from 'node:path';

const port = process.argv[2] ?? '8010';
const folderWeb = resolve(import.meta.dirname, '..', '..', 'web');
const databaseE2e = resolve(folderWeb, 'database', 'e2e.sqlite');

const env = {
    ...process.env,
    APP_ENV: 'testing',
    DB_CONNECTION: 'sqlite',
    DB_DATABASE: databaseE2e,
};

writeFileSync(databaseE2e, '');
const migrasi = spawnSync('php', ['artisan', 'migrate', '--force'], {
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
