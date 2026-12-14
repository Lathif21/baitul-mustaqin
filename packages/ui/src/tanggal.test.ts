import { describe, expect, it } from 'vitest';
import {
    bacaTanggal,
    formatHariTanggal,
    formatLama,
    formatTanggal,
    formatTanggalWaktu,
    formatWaktu,
    rapikanIsianTanggal,
    tanggalJamWib,
} from './tanggal';

describe('UI-02 format tanggal dan waktu WIB', () => {
    it('menampilkan tanggal kalender sebagai DD-MM-YYYY tanpa geser zona', () => {
        expect(formatTanggal('2026-12-06')).toBe('06-12-2026');
    });

    it('menampilkan waktu UTC sebagai jam 24 WIB', () => {
        expect(formatWaktu('2026-12-06T07:05:00Z')).toBe('14:05 WIB');
    });

    it('memindahkan tanggal bila waktu WIB sudah lewat tengah malam', () => {
        expect(formatTanggalWaktu('2026-12-05T17:30:00Z')).toBe('06-12-2026 00:30 WIB');
    });

    it('menerima waktu dengan selisih zona selain UTC', () => {
        expect(formatTanggalWaktu('2026-12-06T09:00:00+02:00')).toBe('06-12-2026 14:00 WIB');
    });

    it('menampilkan nama hari WIB di depan tanggal', () => {
        expect(formatHariTanggal('2026-12-12T03:00:00Z')).toBe('Sabtu, 12-12-2026');
    });

    it('memakai hari WIB bila waktu WIB sudah lewat tengah malam', () => {
        expect(formatHariTanggal('2026-12-12T18:00:00Z')).toBe('Minggu, 13-12-2026');
    });
});

describe('UI-02 membaca tanggal DD-MM-YYYY', () => {
    it('mengubah isian DD-MM-YYYY menjadi YYYY-MM-DD untuk server', () => {
        expect(bacaTanggal(' 06-12-2026 ')).toEqual({ sah: true, iso: '2026-12-06' });
    });

    it('menolak format lain dan tanggal yang tidak ada di kalender', () => {
        for (const isian of ['2026-12-06', '6-12-2026', '31-02-2026', '00-01-2026', '01-13-2026']) {
            expect(bacaTanggal(isian)).toEqual({ sah: false });
        }
    });

    it('menerima 29 Februari hanya di tahun kabisat', () => {
        expect(bacaTanggal('29-02-2028')).toEqual({ sah: true, iso: '2028-02-29' });
        expect(bacaTanggal('29-02-2026')).toEqual({ sah: false });
    });
});

describe('UI-02 merapikan isian tanggal saat diketik', () => {
    it('menyisipkan tanda hubung saat angka tanggal diketik', () => {
        expect(rapikanIsianTanggal('0')).toBe('0');
        expect(rapikanIsianTanggal('06')).toBe('06');
        expect(rapikanIsianTanggal('061')).toBe('06-1');
        expect(rapikanIsianTanggal('0612')).toBe('06-12');
        expect(rapikanIsianTanggal('06122026')).toBe('06-12-2026');
    });

    it('membuang karakter selain angka dan angka lebih dari delapan', () => {
        expect(rapikanIsianTanggal('06/12/2026')).toBe('06-12-2026');
        expect(rapikanIsianTanggal('06-12-20261')).toBe('06-12-2026');
        expect(rapikanIsianTanggal('ab')).toBe('');
    });
});

describe('SAN-05 lama tinggal', () => {
    it('menampilkan hari dan jam', () => {
        expect(formatLama({ hari: 3, jam: 4 })).toBe('3 hari 4 jam');
    });

    it('melewatkan hari bila kurang dari sehari dan jam bila tepat harian', () => {
        expect(formatLama({ hari: 0, jam: 5 })).toBe('5 jam');
        expect(formatLama({ hari: 7, jam: 0 })).toBe('7 hari');
    });

    it('kurang dari satu jam', () => {
        expect(formatLama({ hari: 0, jam: 0 })).toBe('kurang dari 1 jam');
    });
});

describe('KED-04 isian koreksi waktu', () => {
    it('memecah waktu UTC menjadi tanggal dan jam WIB', () => {
        expect(tanggalJamWib('2026-12-11T17:05:00Z')).toEqual({
            tanggal: '2026-12-12',
            jam: '00:05',
        });
    });
});
