// Menjalankan web untuk tes end-to-end dengan database PostgreSQL sendiri (baitul_mustaqin_e2e),
// dikosongkan dan dimigrasi ulang tiap kali. Alamat database diambil dari DATABASE_URL (CI) atau
// web/.env, lalu nama databasenya diganti; password tidak pernah dicetak.
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { envDenganCargo } from './lingkungan.mjs';

const port = process.argv[2] ?? '8010';
const ROOT = resolve(import.meta.dirname, '..', '..');
const WEB = resolve(ROOT, 'web');
const BINARY = resolve(ROOT, 'target', 'debug', process.platform === 'win32' ? 'web.exe' : 'web');

function alamatDatabaseE2e() {
    const berkasEnv = resolve(WEB, '.env');
    const dariEnv = existsSync(berkasEnv)
        ? readFileSync(berkasEnv, 'utf8').match(/^DATABASE_URL=(.*)$/m)?.[1]
        : undefined;
    const alamat = new URL(process.env.DATABASE_URL ?? dariEnv ?? 'postgres://127.0.0.1/');
    alamat.pathname = `/${process.env.DB_DATABASE_E2E ?? 'baitul_mustaqin_e2e'}`;
    return alamat.toString();
}

const env = { ...envDenganCargo(), APP_ENV: 'testing', DATABASE_URL: alamatDatabaseE2e() };

/**
 * @param {string} perintah
 * @param {string[]} argumen
 * @param {string} folder
 */
function jalankanSampaiSelesai(perintah, argumen, folder) {
    const hasil = spawnSync(perintah, argumen, { cwd: folder, env, stdio: 'inherit' });
    if (hasil.status !== 0) {
        process.exit(hasil.status ?? 1);
    }
}

jalankanSampaiSelesai('cargo', ['build', '-p', 'web'], ROOT);
jalankanSampaiSelesai(BINARY, ['migrate:fresh', '--force'], WEB);
spawn(BINARY, ['serve', '--host', '127.0.0.1', '--port', port], {
    cwd: WEB,
    env,
    stdio: 'inherit',
});
