// Mengubah db/wilayah.sql dari github.com/cahyadsn/wilayah (MIT) menjadi CSV `kode,nama` untuk
// seeder wilayah (WIL-01). Kode disimpan tanpa titik, sesuai 03-data-model.md.
// Pakai: node tooling/scripts/konversi-wilayah.mjs <wilayah.sql> <keluaran.csv>
import { readFileSync, writeFileSync } from 'node:fs';

const BARIS_DATA = /\('([0-9.]+)','((?:[^'\\]|\\.|'')*)'\)/g;

/** @param {string} nama */
function rapikanNama(nama) {
    return nama
        .replace(/\\'|''/g, "'")
        .replace(/\s+/g, ' ')
        .trim();
}

/** @param {string} nilai */
function selCsv(nilai) {
    return /[",\n]/.test(nilai) ? `"${nilai.replace(/"/g, '""')}"` : nilai;
}

/** @param {string} sql */
function barisWilayah(sql) {
    return [...sql.matchAll(BARIS_DATA)]
        .map(([, kode = '', nama = '']) => ({
            kode: kode.replace(/\./g, ''),
            nama: rapikanNama(nama),
        }))
        .sort((a, b) => a.kode.length - b.kode.length || a.kode.localeCompare(b.kode));
}

const [masukan, keluaran] = process.argv.slice(2);
if (!masukan || !keluaran) {
    console.error('Pakai: node tooling/scripts/konversi-wilayah.mjs <wilayah.sql> <keluaran.csv>');
    process.exit(1);
}
const baris = barisWilayah(readFileSync(masukan, 'utf8'));
const isi = ['kode,nama', ...baris.map(({ kode, nama }) => `${kode},${selCsv(nama)}`)].join('\n');
writeFileSync(keluaran, `${isi}\n`);
console.log(`${baris.length} wilayah ditulis ke ${keluaran}`);
