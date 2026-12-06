import { describe, expect, it } from 'vitest';
import { type Area, areaPotong, batasiPosisi, posisiAwal, ubahZoom } from './bingkai-foto';

const bingkai = { lebar: 240, tinggi: 320 };
const mendatar = { lebar: 1600, tinggi: 1200 };
const ruang = { gambar: mendatar, bingkai };

/** Piksel utuh: hitungan pecahan menyisakan galat pembulatan kecil. */
function bulat(area: Area): Area {
    const b = (nilai: number) => Math.round(nilai) + 0;
    return { x: b(area.x), y: b(area.y), lebar: b(area.lebar), tinggi: b(area.tinggi) };
}

describe('FOTO-02 crop 3:4', () => {
    it('memulai dengan bagian tengah gambar yang menutup bingkai', () => {
        const area = areaPotong(posisiAwal(ruang), ruang);

        expect(bulat(area)).toEqual({ x: 350, y: 0, lebar: 900, tinggi: 1200 });
        expect(area.lebar / area.tinggi).toBe(3 / 4);
    });

    it('tidak bisa digeser sampai bingkai berisi tepi kosong', () => {
        const posisi = batasiPosisi({ x: 50, y: -999, zoom: 1 }, ruang);

        expect(posisi).toEqual({ x: 0, y: 0, zoom: 1 });
    });

    it('memperbesar dengan titik tengah tetap dan perbesaran dibatasi', () => {
        const awal = posisiAwal(ruang);

        const area = areaPotong(ubahZoom(awal, 2, ruang), ruang);

        expect(bulat(area)).toEqual({ x: 575, y: 300, lebar: 450, tinggi: 600 });
        expect(ubahZoom(awal, 9, ruang).zoom).toBe(3);
    });
});
