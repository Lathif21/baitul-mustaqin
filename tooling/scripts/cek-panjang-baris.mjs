// Memeriksa batas 100 karakter per baris (CLAUDE.md) untuk Rust, termasuk string dan komentar
// yang tidak dipecah rustfmt. TypeScript dan Vue dijaga oxfmt (printWidth 100); string kelas
// panjang di template Vue menjadi bagian review, karena formatter tidak bisa memecahnya.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';

export const BATAS_BARIS = 100;
const pemecahKarakter = new Intl.Segmenter('id', { granularity: 'grapheme' });
const EKSTENSI = /\.rs$/;
const DIKECUALIKAN = [/(^|\/)node_modules\//, /(^|\/)target\//];

/**
 * Apakah berkas (path relatif root, dengan `/`) termasuk yang diperiksa panjang barisnya.
 * @param {string} berkas
 */
export function perluDiperiksa(berkas) {
    return EKSTENSI.test(berkas) && !DIKECUALIKAN.some((pola) => pola.test(berkas));
}

/** @param {string} berkas */
export function barisTerlaluPanjang(berkas) {
    return readFileSync(berkas, 'utf8')
        .split(/\r?\n/)
        .map((isi, indeks) => ({
            berkas,
            nomor: indeks + 1,
            panjang: [...pemecahKarakter.segment(isi)].length,
        }))
        .filter((baris) => baris.panjang > BATAS_BARIS);
}

/** @param {{ berkas: string, nomor: number, panjang: number }} baris */
export function uraikanTemuan({ berkas, nomor, panjang }) {
    return `${berkas}:${nomor}: ${panjang} karakter (batas ${BATAS_BARIS})`;
}

/**
 * Berkas yang masih di index tetapi sudah dihapus atau di-rename di disk dilewati: tidak ada
 * baris yang bisa diperiksa, dan commit bertahap sebelum rename ikut di-commit tetap bisa jalan.
 */
function daftarBerkas() {
    const argumen = ['ls-files', '--cached', '--others', '--exclude-standard'];
    const keluaran = execFileSync('git', argumen, { encoding: 'utf8' });
    return keluaran.split('\n').filter((berkas) => perluDiperiksa(berkas) && existsSync(berkas));
}

function periksaSemua() {
    const temuan = daftarBerkas().flatMap(barisTerlaluPanjang);
    temuan.forEach((baris) => console.error(uraikanTemuan(baris)));
    if (temuan.length > 0) {
        process.exitCode = 1;
        return;
    }
    console.log(`Panjang baris: semua berkas ≤ ${BATAS_BARIS} karakter.`);
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
    periksaSemua();
}
