// Membuat fixtures/impor/data-lama-sintetis.xlsx: lembar data lama karangan untuk tes impor
// (IMP-01). Semua nama dan nomor dikarang; file Excel asli tidak pernah masuk repo (PRIV).
// Jalankan: node tooling/scripts/buat-fixture-impor.mjs
import { writeFileSync } from 'node:fs';
import { crc32 } from 'node:zlib';

const TUJUAN = new URL('../../fixtures/impor/data-lama-sintetis.xlsx', import.meta.url);

/** @typedef {string | number | { tanggal: string }} NilaiSel */

/** Sel `{ tanggal }` ditulis sebagai nomor seri Excel bergaya tanggal. @type {NilaiSel[][]} */
const BARIS = [
    [
        '1',
        'Ahmad Karangan',
        'L',
        'Malang',
        { tanggal: '1999-03-12' },
        'KAB. MALANG',
        { tanggal: '2018-05-01' },
        3,
        'KTP',
        '3507011203990001',
    ],
    [
        '2',
        'Budi Contoh',
        'L',
        'Blitar',
        '05-06-2000',
        'KAB. BLITAR',
        'KTP',
        '3505010506000002',
        2,
        '01072019',
    ],
    [],
    ['3', '', 'P', 'Kediri', '01-01-2001', 'KAB. KEDIRI'],
    ['4', 'Citra Rekaan', 'P', 'Batu', '02-02-2002', 'KOTA BATU', '12052020', '15062021'],
    ['5', 'Siti Rekaan', 'Perempuan', 'Batu', '1999', 'KOTA BATU'],
    ['6', 'Dewi Contoh', '', 'Malang', '01-01-2001', 'KAB. MALANG', 'NIK', '3507014101010003'],
    ['7', 'Eko Karangan', 'X', 'Malang', '02-02-2002', 'KAB. MALANG'],
    ['8', 'Fajar Rekaan', 'L', 'Malang', '03-03-2003', 'KAB MALNG'],
    [
        '9',
        'Gilang Karangan',
        'L',
        'Malang',
        '04-04-2004',
        'KAB. MALANG',
        '01012025',
        99,
        'KTP',
        '3507010404050009',
    ],
    ['10', 'Hana Contoh', 'P', 'Malang', '05-05-2005', ''],
];

/** @param {string} iso */
function seriExcel(iso) {
    return Date.parse(`${iso}T00:00:00Z`) / 86_400_000 + 25_569;
}

/** @param {string} teks */
function escapeXml(teks) {
    return teks.replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');
}

/**
 * @param {NilaiSel} nilai
 * @param {string} ref
 */
function selXml(nilai, ref) {
    if (typeof nilai === 'number') return `<c r="${ref}"><v>${nilai}</v></c>`;
    if (typeof nilai === 'object')
        return `<c r="${ref}" s="1"><v>${seriExcel(nilai.tanggal)}</v></c>`;
    return `<c r="${ref}" t="inlineStr"><is><t>${escapeXml(nilai)}</t></is></c>`;
}

function lembarXml() {
    const baris = BARIS.map((sel, i) => {
        const isi = sel.map((nilai, k) => selXml(nilai, `${String.fromCharCode(65 + k)}${i + 1}`));
        return `<row r="${i + 1}">${isi.join('')}</row>`;
    });
    const ns = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main';
    return `<worksheet xmlns="${ns}"><sheetData>${baris.join('')}</sheetData></worksheet>`;
}

const RELS = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships';
const PKG = 'http://schemas.openxmlformats.org/package/2006';
const MAIN = 'http://schemas.openxmlformats.org/spreadsheetml/2006/main';
const CT = 'application/vnd.openxmlformats-officedocument.spreadsheetml';

function bagianPaket() {
    return {
        '[Content_Types].xml': `<Types xmlns="${PKG}/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/xl/workbook.xml" ContentType="${CT}.sheet.main+xml"/>
<Override PartName="/xl/worksheets/sheet1.xml" ContentType="${CT}.worksheet+xml"/>
<Override PartName="/xl/styles.xml" ContentType="${CT}.styles+xml"/></Types>`,
        '_rels/.rels': `<Relationships xmlns="${PKG}/relationships">
<Relationship Id="rId1" Type="${RELS}/officeDocument" Target="xl/workbook.xml"/></Relationships>`,
        'xl/_rels/workbook.xml.rels': `<Relationships xmlns="${PKG}/relationships">
<Relationship Id="rId1" Type="${RELS}/worksheet" Target="worksheets/sheet1.xml"/>
<Relationship Id="rId2" Type="${RELS}/styles" Target="styles.xml"/></Relationships>`,
        'xl/workbook.xml': `<workbook xmlns="${MAIN}" xmlns:r="${RELS}">
<sheets><sheet name="Data" sheetId="1" r:id="rId1"/></sheets></workbook>`,
        'xl/styles.xml': `<styleSheet xmlns="${MAIN}"><cellXfs count="2"><xf numFmtId="0"/>
<xf numFmtId="14" applyNumberFormat="1"/></cellXfs></styleSheet>`,
        'xl/worksheets/sheet1.xml': lembarXml(),
    };
}

/**
 * Header ZIP tanpa kompresi (stored); cukup untuk calamine dan Excel.
 * @param {Buffer} nama
 * @param {Buffer} isi
 * @param {number} offset
 */
function headerZip(nama, isi, offset) {
    const lokal = Buffer.alloc(30);
    lokal.writeUInt32LE(0x04034b50, 0);
    lokal.writeUInt16LE(20, 4);
    lokal.writeUInt32LE(crc32(isi), 14);
    lokal.writeUInt32LE(isi.length, 18);
    lokal.writeUInt32LE(isi.length, 22);
    lokal.writeUInt16LE(nama.length, 26);
    const pusat = Buffer.alloc(46);
    pusat.writeUInt32LE(0x02014b50, 0);
    pusat.writeUInt16LE(20, 4);
    pusat.writeUInt16LE(20, 6);
    lokal.copy(pusat, 16, 14, 26);
    pusat.writeUInt16LE(nama.length, 28);
    pusat.writeUInt32LE(offset, 42);
    return { lokal, pusat };
}

/**
 * @param {number} jumlah
 * @param {number} ukuranPusat
 * @param {number} offsetPusat
 */
function akhirZip(jumlah, ukuranPusat, offsetPusat) {
    const akhir = Buffer.alloc(22);
    akhir.writeUInt32LE(0x06054b50, 0);
    akhir.writeUInt16LE(jumlah, 8);
    akhir.writeUInt16LE(jumlah, 10);
    akhir.writeUInt32LE(ukuranPusat, 12);
    akhir.writeUInt32LE(offsetPusat, 16);
    return akhir;
}

/** @param {Record<string, string>} bagian */
function zip(bagian) {
    /** @type {Buffer[]} */
    const lokal = [];
    /** @type {Buffer[]} */
    const pusat = [];
    let offset = 0;
    for (const [namaFile, teks] of Object.entries(bagian)) {
        const [nama, isi] = [Buffer.from(namaFile), Buffer.from(teks)];
        const header = headerZip(nama, isi, offset);
        lokal.push(header.lokal, nama, isi);
        pusat.push(header.pusat, nama);
        offset += header.lokal.length + nama.length + isi.length;
    }
    const direktori = Buffer.concat(pusat);
    const akhir = akhirZip(Object.keys(bagian).length, direktori.length, offset);
    return Buffer.concat([...lokal, direktori, akhir]);
}

writeFileSync(TUJUAN, zip(bagianPaket()));
