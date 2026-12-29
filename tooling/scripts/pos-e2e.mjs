// Persiapan e2e aplikasi pos (Windows): build pos, server web e2e di port sendiri, Admin dan data
// sintetis, folder data pos sementara, lalu tauri-driver dengan msedgedriver yang cocok dengan
// WebView2. Data pos asli dan token perangkat asli tidak tersentuh (POS_FOLDER_DATA,
// POS_KEYRING_LAYANAN). Proses yang dijalankan di sini dihentikan oleh `hentikanSemua`.
import { spawn, spawnSync } from 'node:child_process';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { download } from 'edgedriver';
import { ROOT } from './web-e2e.mjs';
import { envDenganCargo } from './lingkungan.mjs';

export const PORT_WEB = 8011;
export const PORT_DRIVER = 4444;
export const APLIKASI_POS = resolve(ROOT, 'target', 'debug', 'pos.exe');

/** @type {import('node:child_process').ChildProcess[]} */
const proses = [];

/**
 * @param {string} perintah
 * @param {string[]} argumen
 */
function jalankanSampaiSelesai(perintah, argumen) {
    const hasil = spawnSync(perintah, argumen, {
        cwd: ROOT,
        env: envDenganCargo(),
        stdio: 'inherit',
        shell: true,
    });
    if (hasil.status !== 0) throw new Error(`Gagal: ${perintah} ${argumen.join(' ')}`);
}

/**
 * @param {string} alamat
 * @param {number} batasMs
 */
async function tungguSiap(alamat, batasMs) {
    const akhir = Date.now() + batasMs;
    while (Date.now() < akhir) {
        const jawaban = await fetch(alamat).catch(() => undefined);
        if (jawaban !== undefined) return;
        await new Promise((selesai) => setTimeout(selesai, 1000));
    }
    throw new Error(`${alamat} tidak siap dalam ${batasMs / 1000} detik.`);
}

/** Build debug dengan tampilan terbundel, tanpa installer. */
export function buildPos() {
    jalankanSampaiSelesai('npm', [
        'run',
        'tauri',
        '-w',
        'pos',
        '--',
        'build',
        '--debug',
        '--no-bundle',
    ]);
}

export async function jalankanServerWeb() {
    const server = spawn('node', ['scripts/server-e2e.mjs', String(PORT_WEB)], {
        cwd: resolve(ROOT, 'tooling'),
        stdio: 'inherit',
    });
    proses.push(server);
    await tungguSiap(`http://127.0.0.1:${PORT_WEB}/up`, 600_000);
    return `http://127.0.0.1:${PORT_WEB}`;
}

/** Folder data, layanan Credential Manager, dan "printer" berkas khusus tes; diwarisi aplikasi. */
export function siapkanLingkunganPos() {
    const folder = mkdtempSync(join(tmpdir(), 'pos-e2e-'));
    const struk = join(folder, 'struk.bin');
    writeFileSync(struk, '');
    process.env.POS_FOLDER_DATA = folder;
    process.env.POS_KEYRING_LAYANAN = 'id.baitulmustaqin.pos.e2e';
    process.env.PRINTER_TANDA_TERIMA = struk;
}

/** Versi WebView2 Runtime terpasang, dari registry Edge Update. */
function versiWebView2() {
    const kunci =
        'HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\' +
        '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';
    const hasil = spawnSync('reg', ['query', kunci, '/v', 'pv'], { encoding: 'utf8' });
    const versi = /pv\s+REG_SZ\s+(\S+)/.exec(hasil.stdout)?.[1];
    if (versi === undefined) throw new Error('WebView2 Runtime tidak ditemukan.');
    return versi;
}

export async function jalankanTauriDriver() {
    const driverEdge = await download(versiWebView2());
    const driver = spawn('tauri-driver', ['--native-driver', driverEdge], {
        env: envDenganCargo(),
        stdio: 'inherit',
    });
    proses.push(driver);
    await tungguSiap(`http://127.0.0.1:${PORT_DRIVER}/status`, 30_000);
}

/** Pohon proses ikut dihentikan, termasuk server web dan worker antrean di bawah node. */
export function hentikanSemua() {
    for (const satu of proses) {
        if (satu.pid !== undefined) {
            spawnSync('taskkill', ['/pid', String(satu.pid), '/T', '/F'], { stdio: 'ignore' });
        }
    }
}
