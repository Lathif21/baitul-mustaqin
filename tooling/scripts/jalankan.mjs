// Menjalankan satu grup pemeriksaan untuk semua bahasa: `statis`, `unit`, atau `format`.
// `npm run verify` = statis + unit; dijalankan dari root lewat skrip di package.json root.
// Rust memakai workspace Cargo di root (web, pos, crates/aturan).
import { spawnSync } from 'node:child_process';
import { resolve } from 'node:path';
import { envDenganCargo } from './lingkungan.mjs';

const ROOT = resolve(import.meta.dirname, '..', '..');
const TOOLING = resolve(ROOT, 'tooling');
const WEB = resolve(ROOT, 'web');
const POS = resolve(ROOT, 'pos');
const UI = resolve(ROOT, 'packages', 'ui');

/** @typedef {{ nama: string, perintah: string, folder: string }} Langkah */

/** @type {(nama: string, perintah: string, folder?: string) => Langkah} */
const langkah = (nama, perintah, folder = ROOT) => ({ nama, perintah, folder });

const STATIS = [
    langkah('Format dan lint tooling (Vite+)', 'npx vp check', TOOLING),
    langkah('Format dan lint web (Vite+)', 'npx vp check', WEB),
    langkah('Format dan lint pos (Vite+)', 'npx vp check', POS),
    langkah('Format dan lint packages/ui (Vite+)', 'npx vp check', UI),
    langkah('Tipe tooling (tsc)', 'npx tsc --noEmit', TOOLING),
    langkah('Tipe web (vue-tsc)', 'npx vue-tsc --noEmit', WEB),
    langkah('Tipe pos (vue-tsc)', 'npx vue-tsc --noEmit', POS),
    langkah('Tipe packages/ui (vue-tsc)', 'npx vue-tsc --noEmit', UI),
    langkah('Format Rust (rustfmt)', 'cargo fmt --check'),
    langkah('Lint dan batas kode Rust (Clippy)', 'cargo clippy --all-targets -- -D warnings'),
    langkah('Panjang baris Rust', 'node tooling/scripts/cek-panjang-baris.mjs'),
];

const UNIT = [
    langkah('Tes packages/ui (Vitest)', 'npm test', UI),
    langkah('Tes Rust (cargo test, butuh PostgreSQL)', 'cargo test'),
];

const FORMAT = [
    langkah('Format tooling (oxfmt)', 'npx vp fmt', TOOLING),
    langkah('Format web (oxfmt)', 'npx vp fmt', WEB),
    langkah('Format pos (oxfmt)', 'npx vp fmt', POS),
    langkah('Format packages/ui (oxfmt)', 'npx vp fmt', UI),
    langkah('Format Rust (rustfmt)', 'cargo fmt'),
];

/** @type {Record<string, Langkah[]>} */
const GRUP = { statis: STATIS, unit: UNIT, format: FORMAT, verify: [...STATIS, ...UNIT] };

/** @param {Langkah} langkahIni */
function jalankanLangkah({ nama, perintah, folder }) {
    console.log(`\n▶ ${nama}`);
    const hasil = spawnSync(perintah, {
        cwd: folder,
        shell: true,
        stdio: 'inherit',
        env: envDenganCargo(),
    });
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
    gagal.forEach((nama) => console.error(`✗ Gagal: ${nama}`));
    return gagal.length === 0;
}

process.exitCode = jalankanGrup(process.argv[2] ?? 'verify') ? 0 : 1;
