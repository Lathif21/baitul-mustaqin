import { describe, expect, it } from 'vitest';
import { geserAktif, kelompokkan, saringPilihan, type Pilihan } from './pilihan';

const KABKOTA: Pilihan[] = [
    { kode: '3507', nama: 'Kabupaten Malang', kelompok: 'Jawa Timur' },
    { kode: '3573', nama: 'Kota Malang', kelompok: 'Jawa Timur' },
    { kode: '3578', nama: 'Kota Surabaya', kelompok: 'Jawa Timur' },
    { kode: '3201', nama: 'Kabupaten Bogor', kelompok: 'Jawa Barat' },
];

function nama(daftar: Pilihan[]): string[] {
    return daftar.map((satu) => satu.nama);
}

describe('WIL-02 mencari pilihan dropdown', () => {
    it('menampilkan semua pilihan bila kata pencarian kosong', () => {
        expect(saringPilihan(KABKOTA, '  ')).toEqual(KABKOTA);
    });

    it('mencocokkan bagian nama tanpa membedakan huruf besar dan kecil', () => {
        expect(nama(saringPilihan(KABKOTA, 'SURA'))).toEqual(['Kota Surabaya']);
    });

    it('meminta setiap kata pencarian ada di nama', () => {
        expect(nama(saringPilihan(KABKOTA, 'kab malang'))).toEqual(['Kabupaten Malang']);
    });

    it('mencocokkan nama kelompok, misalnya provinsi dari kab/kota', () => {
        expect(nama(saringPilihan(KABKOTA, 'jawa barat'))).toEqual(['Kabupaten Bogor']);
    });

    it('mengembalikan daftar kosong bila tidak ada yang cocok', () => {
        expect(saringPilihan(KABKOTA, 'papua')).toEqual([]);
    });
});

describe('WIL-02 kelompok pilihan dropdown', () => {
    it('mengelompokkan pilihan berurutan dengan kelompok yang sama', () => {
        const hasil = kelompokkan(KABKOTA);
        expect(hasil.map((satu) => satu.judul)).toEqual(['Jawa Timur', 'Jawa Barat']);
        expect(hasil[0]?.pilihan).toHaveLength(3);
    });

    it('memberi judul kosong pada pilihan tanpa kelompok', () => {
        const hasil = kelompokkan([{ kode: '35', nama: 'Jawa Timur' }]);
        expect(hasil).toEqual([{ judul: null, pilihan: [{ kode: '35', nama: 'Jawa Timur' }] }]);
    });
});

describe('WIL-02 pilihan aktif saat memakai keyboard', () => {
    it('berpindah ke pilihan berikutnya dan sebelumnya', () => {
        expect(geserAktif(1, 1, 4)).toBe(2);
        expect(geserAktif(1, -1, 4)).toBe(0);
    });

    it('tidak melewati pilihan pertama dan terakhir', () => {
        expect(geserAktif(3, 1, 4)).toBe(3);
        expect(geserAktif(0, -1, 4)).toBe(0);
    });

    it('menunjuk -1 bila tidak ada pilihan', () => {
        expect(geserAktif(0, 1, 0)).toBe(-1);
    });
});
