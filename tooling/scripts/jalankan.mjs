// Menjalankan satu grup pemeriksaan untuk semua bahasa: `statis`, `unit`, atau `format`.
// `npm run verify` = statis + unit; dijalankan dari root lewat skrip di package.json root. Langkah Rust ikut begitu pos/src-tauri ada (Langkah 6).
import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { resolve } from 'node:path';

const ROOT = resolve(import.meta.dirname, '..', '..');
const TOOLING = resolve(ROOT, 'tooling');
const WEB = resolve(ROOT, 'web');
const UI = resolve(ROOT, 'packages', 'ui');
const RUST = resolve(ROOT, 'pos', 'src-tauri');
const adaRust = existsSync(resolve(RUST, 'Cargo.toml'));

const ARGUMEN_PHPMD = 'app database routes --format text --ruleset phpmd.xml --no-progress';

/** @typedef {{ nama: string, perintah: string, folder: string }} Langkah */

/** @type {(nama: string, perintah: string, folder?: string) => Langkah} */
const langkah = (nama, perintah, folder = ROOT) => ({ nama, perintah, folder });
/** @type {(alat: string, ...argumen: string[]) => string} */
const php = (alat, ...argumen) => `php vendor/bin/${alat} ${argumen.join(' ')}`;

const STATIS = [
    langkah('Format dan lint tooling (Vite+)', 'npx vp check', TOOLING),
    langkah('Format dan lint web (Vite+)', 'npx vp check', WEB),
    langkah('Format dan lint packages/ui (Vite+)', 'npx vp check', UI),
    langkah('Tipe tooling (tsc)', 'npx tsc --noEmit', TOOLING),
    langkah('Tipe web (vue-tsc)', 'npx vue-tsc --noEmit', WEB),
    langkah('Tipe packages/ui (vue-tsc)', 'npx vue-tsc --noEmit', UI),
    langkah('Format PHP (Pint)', php('pint', '--parallel', '--test'), WEB),
    langkah('Analisis PHP (PHPStan)', php('phpstan', 'analyse', '--no-progress'), WEB),
    langkah('Batas kode PHP (PHPMD)', php('phpmd', 'analyze', ARGUMEN_PHPMD), WEB),
    langkah('Panjang baris PHP dan Rust', 'node tooling/scripts/cek-panjang-baris.mjs'),
    ...(adaRust ? langkahRustStatis() : []),
];

const UNIT = [
    langkah('Tes PHP (Pest)', php('pest', '--colors=never'), WEB),
    langkah('Tes packages/ui (Vitest)', 'npm test', UI),
    ...(adaRust ? [langkah('Tes Rust (cargo test)', 'cargo test', RUST)] : []),
];

const FORMAT = [
    langkah('Format tooling (oxfmt)', 'npx vp fmt', TOOLING),
    langkah('Format web (oxfmt)', 'npx vp fmt', WEB),
    langkah('Format packages/ui (oxfmt)', 'npx vp fmt', UI),
    langkah('Format PHP (Pint)', php('pint', '--parallel'), WEB),
    ...(adaRust ? [langkah('Format Rust (rustfmt)', 'cargo fmt', RUST)] : []),
];

/** @type {Record<string, Langkah[]>} */
const GRUP = { statis: STATIS, unit: UNIT, format: FORMAT, verify: [...STATIS, ...UNIT] };

function langkahRustStatis() {
    return [
        langkah('Format Rust (rustfmt)', 'cargo fmt --check', RUST),
        langkah('Lint Rust (Clippy)', 'cargo clippy --all-targets -- -D warnings', RUST),
    ];
}

/** @param {Langkah} langkahIni */
function jalankanLangkah({ nama, perintah, folder }) {
    console.log(`\n▶ ${nama}`);
    const hasil = spawnSync(perintah, { cwd: folder, shell: true, stdio: 'inherit' });
    return hasil.status === 0;
}

/** @param {string} namaGrup */
function jalankanGrup(namaGrup) {
    const daftar = GRUP[namaGrup];
    if (!daftar) {
        console.error(`Grup tidak dikenal: ${namaGrup}. Pilihan: ${Object.keys(GRUP).join(', ')}`);
        return false;
    }
    const gagal = daftar.filter((item) => !jalankanLangkah(item)).map((item) => item.nama);
    if (!adaRust) {
        console.log('\n• Langkah Rust dilewati: pos/src-tauri belum ada (Langkah 6).');
    }
    gagal.forEach((nama) => console.error(`✗ Gagal: ${nama}`));
    return gagal.length === 0;
}

process.exitCode = jalankanGrup(process.argv[2] ?? 'verify') ? 0 : 1;
