// Menjalankan web untuk tes end-to-end dengan database PostgreSQL sendiri (lihat web-e2e.mjs),
// dikosongkan, dimigrasi ulang, dan diisi data wilayah tiap kali. APP_KEY dibuat baru tiap kali
// (kunci sekali pakai), karena CI tidak punya web/.env dan sesi e2e tidak perlu bertahan.
import { spawn, spawnSync } from 'node:child_process';
import { BINARY, ROOT, WEB, envE2e } from './web-e2e.mjs';

const port = process.argv[2] ?? '8010';
const env = { ...envE2e(), APP_KEY: '' };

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

function kunciAplikasiSekaliPakai() {
    const hasil = spawnSync(BINARY, ['key:generate', '--show'], {
        cwd: WEB,
        env,
        encoding: 'utf8',
    });
    const kunci = hasil.stdout.trim();
    if (hasil.status !== 0 || !kunci.startsWith('base64:')) {
        console.error('Gagal membuat APP_KEY untuk e2e.');
        process.exit(1);
    }
    return kunci;
}

jalankanSampaiSelesai('cargo', ['build', '-p', 'web'], ROOT);
env.APP_KEY = kunciAplikasiSekaliPakai();
jalankanSampaiSelesai(BINARY, ['migrate:fresh', '--force'], WEB);
jalankanSampaiSelesai(BINARY, ['db:seed', '--force'], WEB);
// Worker antrean ikut jalan, agar impor data lama dibaca seperti di produksi (IMP-01).
for (const argumen of [['serve', '--host', '127.0.0.1', '--port', port], ['queue:work']]) {
    spawn(BINARY, argumen, { cwd: WEB, env, stdio: 'inherit' });
}
