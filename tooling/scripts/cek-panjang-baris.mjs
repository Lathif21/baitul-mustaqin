// Memeriksa batas 100 karakter per baris (CLAUDE.md) untuk PHP dan Rust. TypeScript dan Vue
// dijaga oxfmt (printWidth 100); string kelas panjang di template Vue dan Blade menjadi bagian
// review, karena formatter tidak bisa memecahnya.
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';

const BATAS = 100;
const pemecahKarakter = new Intl.Segmenter('id', { granularity: 'grapheme' });
const EKSTENSI = /\.(php|rs)$/;
const DIKECUALIKAN = [
    /\.blade\.php$/,
    /(^|\/)vendor\//,
    /(^|\/)node_modules\//,
    /^web\/resources\/js\/components\/ui\//,
    /^web\/resources\/js\/(actions|routes|wayfinder)\//,
    /^web\/bootstrap\/cache\//,
    /^web\/storage\//,
    /^web\/public\//,
];

function daftarBerkas() {
    const keluaran = execFileSync(
        'git',
        ['ls-files', '--cached', '--others', '--exclude-standard'],
        {
            encoding: 'utf8',
        },
    );
    return keluaran
        .split('\n')
        .filter((berkas) => EKSTENSI.test(berkas))
        .filter((berkas) => !DIKECUALIKAN.some((pola) => pola.test(berkas)));
}

/** @param {string} berkas */
function barisTerlaluPanjang(berkas) {
    return readFileSync(berkas, 'utf8')
        .split(/\r?\n/)
        .map((isi, indeks) => ({
            berkas,
            nomor: indeks + 1,
            panjang: [...pemecahKarakter.segment(isi)].length,
        }))
        .filter((baris) => baris.panjang > BATAS);
}

const temuan = daftarBerkas().flatMap(barisTerlaluPanjang);
for (const { berkas, nomor, panjang } of temuan) {
    console.error(`${berkas}:${nomor}: ${panjang} karakter (batas ${BATAS})`);
}
if (temuan.length > 0) {
    process.exitCode = 1;
} else {
    console.log(`Panjang baris: semua berkas ≤ ${BATAS} karakter.`);
}
