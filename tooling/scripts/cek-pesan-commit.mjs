// Memeriksa pesan commit sesuai Conventional Commits di CLAUDE.md:
// `type(scope): subject`, scope = nama folder fitur huruf kecil, subject tanpa titik di akhir.
import { readFileSync } from 'node:fs';

const JENIS = ['feat', 'fix', 'docs', 'style', 'refactor', 'perf', 'test', 'build', 'ci', 'chore'];
const POLA = new RegExp(`^(${JENIS.join('|')})(\\([a-z0-9-]+\\))?!?: [a-z0-9].*[^.]$`);
const DILEWATI = /^(Merge|Revert|fixup!|squash!) /;

/** @param {string} berkas */
function judulCommit(berkas) {
    const isi = readFileSync(berkas, 'utf8');
    return isi.split(/\r?\n/).find((baris) => baris.trim() !== '' && !baris.startsWith('#')) ?? '';
}

/** @param {string} judul */
function masalah(judul) {
    if (DILEWATI.test(judul) || POLA.test(judul)) {
        return undefined;
    }
    return [
        `Pesan commit tidak sesuai format: "${judul}"`,
        'Format: type(scope): subject — contoh: feat(kedatangan): reject scan masuk without izin',
        `type: ${JENIS.join(', ')}; scope dan subject huruf kecil; tanpa titik di akhir.`,
    ].join('\n');
}

const pesan = masalah(judulCommit(process.argv[2] ?? '.git/COMMIT_EDITMSG'));
if (pesan) {
    console.error(pesan);
    process.exitCode = 1;
}
