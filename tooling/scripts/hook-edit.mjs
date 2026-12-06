// Hook PostToolUse Claude Code (.claude/settings.json): memformat dan me-lint satu berkas yang baru
// diedit. Temuan dikirim balik lewat stderr dengan exit code 2 agar langsung diperbaiki.
// PHPStan, vue-tsc, dan Clippy terlalu lambat per edit; ketiganya tetap di `npm run verify`.
import { spawnSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { dirname, relative, resolve } from 'node:path';
import { barisTerlaluPanjang, perluDiperiksa, uraikanTemuan } from './cek-panjang-baris.mjs';

const ROOT = resolve(import.meta.dirname, '..', '..');
const WEB = resolve(ROOT, 'web');
const RUST = resolve(ROOT, 'pos', 'src-tauri');
const EKSTENSI_JS = /\.(ts|vue|mjs|js)$/;
const PHP_DENGAN_PHPMD = /^web\/(app|database|routes)\//;
// Pesan vp saat berkas dikecualikan konfigurasi workspace (misalnya komponen shadcn): bukan temuan.
const TANPA_TARGET = ['Expected at least one target file', 'No files found to lint'];

/** @typedef {{ berhasil: boolean, keluaran: string }} HasilPerintah */

/**
 * @param {string} perintah
 * @param {string} folder
 * @returns {HasilPerintah}
 */
function jalankan(perintah, folder) {
    const hasil = spawnSync(perintah, { cwd: folder, shell: true, encoding: 'utf8' });
    const keluaran = `${hasil.stdout ?? ''}${hasil.stderr ?? ''}`.trim();
    return { berhasil: hasil.status === 0, keluaran };
}

/** @param {string} path */
const kutip = (path) => JSON.stringify(path);

/** Path relatif dengan `/`, karena alat seperti vp tidak mengenali `\` di Windows.
 * @param {string} dari
 * @param {string} ke
 */
const pathRelatif = (dari, ke) => relative(dari, ke).split('\\').join('/');

/** Membandingkan lewat `relative`, karena huruf drive bisa berbeda (`d:` dan `D:`) di Windows.
 * @param {string} folder
 * @param {string} path
 */
const adaDiDalam = (folder, path) => {
    const sisa = relative(folder, path);
    return sisa !== '' && !sisa.startsWith('..');
};

/** @param {string} berkas path absolut */
function workspaceVite(berkas) {
    let folder = dirname(berkas);
    while (adaDiDalam(ROOT, folder)) {
        if (existsSync(resolve(folder, 'vite.config.ts'))) {
            return folder;
        }
        folder = dirname(folder);
    }
    return undefined;
}

/** @param {string} berkas path absolut */
function periksaJs(berkas) {
    const folder = workspaceVite(berkas);
    if (!folder) {
        return [];
    }
    const target = kutip(pathRelatif(folder, berkas));
    return [`npx vp fmt ${target}`, `npx vp lint ${target}`]
        .map((perintah) => jalankan(perintah, folder))
        .filter(
            (hasil) =>
                !hasil.berhasil && !TANPA_TARGET.some((pesan) => hasil.keluaran.includes(pesan)),
        )
        .map((hasil) => hasil.keluaran);
}

/** @param {string} relatifRoot */
function perintahPhp(relatifRoot) {
    const target = kutip(relatifRoot.replace(/^web\//, ''));
    const perintah = [`php vendor/bin/pint ${target}`];
    if (PHP_DENGAN_PHPMD.test(relatifRoot)) {
        const argumen = '--format text --ruleset phpmd.xml --no-progress';
        perintah.push(`php vendor/bin/phpmd analyze ${target} ${argumen}`);
    }
    return perintah;
}

/** @param {string} relatifRoot path relatif root dengan `/` */
function periksaPhp(relatifRoot) {
    if (!relatifRoot.startsWith('web/') || relatifRoot.endsWith('.blade.php')) {
        return [];
    }
    return perintahPhp(relatifRoot)
        .map((perintah) => jalankan(perintah, WEB))
        .filter((hasil) => !hasil.berhasil)
        .map((hasil) => hasil.keluaran || 'Perintah PHP gagal. Apakah `php` ada di PATH?');
}

/** @param {string} berkas path absolut; cargo fmt membaca edition dari Cargo.toml crate */
function periksaRust(berkas) {
    if (!existsSync(resolve(RUST, 'Cargo.toml')) || !adaDiDalam(RUST, berkas)) {
        return [];
    }
    const hasil = jalankan(`cargo fmt -- ${kutip(berkas)}`, RUST);
    return hasil.berhasil ? [] : [hasil.keluaran];
}

/** @param {string} relatifRoot */
function periksaPanjangBaris(relatifRoot) {
    if (!perluDiperiksa(relatifRoot)) {
        return [];
    }
    const temuan = barisTerlaluPanjang(resolve(ROOT, relatifRoot)).map((baris) =>
        uraikanTemuan({ ...baris, berkas: relatifRoot }),
    );
    return temuan.length > 0 ? [temuan.join('\n')] : [];
}

/** @param {string} berkas path absolut */
function periksaBerkas(berkas) {
    const relatifRoot = pathRelatif(ROOT, berkas);
    if (!adaDiDalam(ROOT, berkas) || /(^|\/)(vendor|node_modules)\//.test(relatifRoot)) {
        return [];
    }
    if (EKSTENSI_JS.test(berkas)) {
        return periksaJs(berkas);
    }
    if (berkas.endsWith('.php')) {
        return [...periksaPhp(relatifRoot), ...periksaPanjangBaris(relatifRoot)];
    }
    if (berkas.endsWith('.rs')) {
        return [...periksaRust(berkas), ...periksaPanjangBaris(relatifRoot)];
    }
    return [];
}

function berkasYangDiedit() {
    const masukan = JSON.parse(readFileSync(0, 'utf8'));
    const path = masukan?.tool_input?.file_path;
    return typeof path === 'string' && existsSync(path) ? resolve(path) : undefined;
}

const berkas = berkasYangDiedit();
const temuan = berkas ? periksaBerkas(berkas) : [];
if (temuan.length > 0) {
    console.error(`Hook format/lint menemukan masalah di ${berkas}:\n\n${temuan.join('\n\n')}`);
    process.exitCode = 2;
}
