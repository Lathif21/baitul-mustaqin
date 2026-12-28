// Rilis aplikasi pos (OP-15, D-98), dijalankan pengurus di Windows dengan kunci updater miliknya:
//   npm run rilis:pos -- "Catatan rilis singkat"
// Menolak jalan tanpa kunci publik di tauri.conf.json, tanpa kunci privat di variabel
// lingkungan, atau bila versinya tidak lebih tinggi dari rilis sebelumnya. Hasilnya di
// dist-rilis/<versi>/, siap disalin ke storage/app/private/pos-rilis/<versi>/ di server.
import { spawnSync } from 'node:child_process';
import {
    copyFileSync,
    existsSync,
    mkdirSync,
    readFileSync,
    readdirSync,
    writeFileSync,
} from 'node:fs';
import { join, resolve } from 'node:path';
import { ROOT } from './web-e2e.mjs';
import { envDenganCargo } from './lingkungan.mjs';

const KONFIGURASI = resolve(ROOT, 'pos', 'src-tauri', 'tauri.conf.json');
const FOLDER_RILIS = resolve(ROOT, 'dist-rilis');
const FOLDER_NSIS = resolve(ROOT, 'target', 'release', 'bundle', 'nsis');
const POLA_VERSI = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;

/**
 * @param {string} pesan
 * @returns {never}
 */
function tolak(pesan) {
    console.error(`Rilis dibatalkan: ${pesan}`);
    process.exit(1);
}

/** @param {string} versi @returns {number[]} */
function angka(versi) {
    return versi.split('.').map(Number);
}

/** @param {string} a @param {string} b */
function lebihBaru(a, b) {
    const [x, y] = [angka(a), angka(b)];
    const beda = x.findIndex((nilai, i) => nilai !== y[i]);
    return beda !== -1 && x[beda] > y[beda];
}

/** Versi dan kunci publik dari tauri.conf.json. */
function bacaKonfigurasi() {
    const konfigurasi = JSON.parse(readFileSync(KONFIGURASI, 'utf8'));
    const versi = String(konfigurasi.version ?? '');
    const kunciPublik = String(konfigurasi.plugins?.updater?.pubkey ?? '').trim();
    if (!POLA_VERSI.test(versi)) tolak(`versi "${versi}" bukan MAYOR.MINOR.PATCH.`);
    if (kunciPublik === '') {
        tolak('plugins.updater.pubkey di tauri.conf.json masih kosong. Lihat docs/rilis-pos.md.');
    }
    return versi;
}

function periksaKunciPrivat() {
    if (!process.env.TAURI_SIGNING_PRIVATE_KEY) {
        tolak('TAURI_SIGNING_PRIVATE_KEY belum diisi (jalur atau isi kunci privat updater).');
    }
    if (process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD === undefined) {
        tolak('TAURI_SIGNING_PRIVATE_KEY_PASSWORD belum diisi.');
    }
}

/** @param {string} versi */
function periksaVersiNaik(versi) {
    const lama = existsSync(FOLDER_RILIS) ? readdirSync(FOLDER_RILIS) : [];
    const sebelumnya = lama.filter((nama) => POLA_VERSI.test(nama));
    const lebihTinggi = sebelumnya.find((nama) => !lebihBaru(versi, nama));
    if (lebihTinggi) tolak(`versi ${versi} tidak lebih tinggi dari rilis ${lebihTinggi}.`);
}

function buildInstaller() {
    const hasil = spawnSync('npm', ['run', 'tauri', '-w', 'pos', '--', 'build'], {
        cwd: ROOT,
        env: envDenganCargo(),
        stdio: 'inherit',
        shell: true,
    });
    if (hasil.status !== 0) tolak('build installer gagal.');
}

/** @param {string} versi @param {string} catatan */
function salinRilis(versi, catatan) {
    const installer = readdirSync(FOLDER_NSIS).find((nama) =>
        nama.endsWith(`_${versi}_x64-setup.exe`),
    );
    if (!installer) tolak(`installer ${versi} tidak ditemukan di ${FOLDER_NSIS}.`);
    const tujuan = join(FOLDER_RILIS, versi);
    mkdirSync(tujuan, { recursive: true });
    copyFileSync(join(FOLDER_NSIS, installer), join(tujuan, 'pos-setup.exe'));
    copyFileSync(join(FOLDER_NSIS, `${installer}.sig`), join(tujuan, 'pos-setup.exe.sig'));
    writeFileSync(join(tujuan, 'catatan.txt'), `${catatan}\n`);
    return tujuan;
}

function rilis() {
    const catatan = process.argv.slice(2).join(' ').trim();
    if (catatan === '') tolak('tulis catatan rilis: npm run rilis:pos -- "Catatan rilis".');
    const versi = bacaKonfigurasi();
    periksaKunciPrivat();
    periksaVersiNaik(versi);
    buildInstaller();
    const tujuan = salinRilis(versi, catatan);
    console.log(`Rilis ${versi} siap di ${tujuan}.`);
    console.log(`Salin folder itu ke storage/app/private/pos-rilis/${versi}/ di server staging,`);
    console.log('uji pembaruan di pos staging, lalu salin ke server produksi.');
}

rilis();
