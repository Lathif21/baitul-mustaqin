import { describe, expect, it } from 'vitest';
import { tampilanNotifikasi } from './notifikasi-scan';

describe('UI-03 notifikasi scan', () => {
    it('penolakan dibacakan sebagai alert dengan label teks', () => {
        expect(tampilanNotifikasi('ditolak')).toEqual({
            label: 'Ditolak',
            kelas: 'kotak-galat',
            peran: 'alert',
        });
    });

    it('scan berhasil memakai warna dan label yang berbeda dari penolakan', () => {
        const berhasil = tampilanNotifikasi('berhasil');
        const ditolak = tampilanNotifikasi('ditolak');

        expect(berhasil.kelas).not.toBe(ditolak.kelas);
        expect(berhasil.label).toBe('Berhasil');
        expect(berhasil.peran).toBe('status');
    });
});
