// Lokasi binary web dan database PostgreSQL khusus e2e (baitul_mustaqin_e2e), dipakai bersama oleh
// server e2e dan persiapan akun Playwright. Alamat database diambil dari DATABASE_URL (CI) atau
// web/.env, lalu nama databasenya diganti; password database tidak pernah dicetak.
import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { envDenganCargo } from './lingkungan.mjs';

export const ROOT = resolve(import.meta.dirname, '..', '..');
export const WEB = resolve(ROOT, 'web');
export const BINARY = resolve(
    ROOT,
    'target',
    'debug',
    process.platform === 'win32' ? 'web.exe' : 'web',
);

function alamatDatabaseE2e() {
    const berkasEnv = resolve(WEB, '.env');
    const dariEnv = existsSync(berkasEnv)
        ? readFileSync(berkasEnv, 'utf8').match(/^DATABASE_URL=(.*)$/m)?.[1]
        : undefined;
    const alamat = new URL(process.env.DATABASE_URL ?? dariEnv ?? 'postgres://127.0.0.1/');
    alamat.pathname = `/${process.env.DB_DATABASE_E2E ?? 'baitul_mustaqin_e2e'}`;
    return alamat.toString();
}

/** @returns {NodeJS.ProcessEnv} */
export function envE2e() {
    return { ...envDenganCargo(), APP_ENV: 'testing', DATABASE_URL: alamatDatabaseE2e() };
}
