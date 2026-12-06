// Membuat Admin e2e lewat perintah `akun:buat-admin` (D-51) setelah server e2e siap dan database
// dimigrasi. Password acaknya hanya diteruskan ke worker tes lewat environment, tidak pernah ke
// file atau log.
import { spawnSync } from 'node:child_process';
import { BINARY, WEB, envE2e } from '../../scripts/web-e2e.mjs';

export const USERNAME_ADMIN_E2E = 'admin-e2e';

export default function siapkanAdmin(): void {
    const hasil = spawnSync(BINARY, ['akun:buat-admin', USERNAME_ADMIN_E2E, 'Admin E2E'], {
        cwd: WEB,
        env: envE2e(),
        encoding: 'utf8',
    });
    const password = hasil.stdout.trim();
    if (hasil.status !== 0 || password === '') {
        throw new Error(`Gagal membuat Admin e2e: ${hasil.stderr}`);
    }
    process.env.E2E_PASSWORD_ADMIN = password;
}
