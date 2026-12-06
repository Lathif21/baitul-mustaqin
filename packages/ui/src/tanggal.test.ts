import { describe, expect, it } from 'vitest';
import { bacaTanggal, formatTanggal, formatTanggalWaktu, formatWaktu } from './tanggal';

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
