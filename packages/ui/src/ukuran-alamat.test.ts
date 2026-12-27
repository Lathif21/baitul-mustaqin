import { describe, expect, it } from 'vitest';
import { ukuranAlamat } from './ukuran-alamat';

const PENDEK = ['RT 001/RW 002', 'Desa/Kel. Tulungrejo', 'Kec. Donomulyo', 'Kabupaten Malang'];

describe('KRT-01 alamat panjang mengecil agar muat di kartu', () => {
    it('alamat pendek memakai ukuran normal', () => {
        expect(ukuranAlamat(PENDEK)).toBe('normal');
    });

    it('alamat yang lebih panjang memakai ukuran kecil', () => {
        const baris = ['Jl. Raya Sumbersari Gang Melati Nomor 125 Blok C', ...PENDEK, 'Jawa Timur'];

        expect(ukuranAlamat(baris)).toBe('kecil');
    });

    it('alamat sangat panjang memakai ukuran terkecil', () => {
        const detail =
            'Perumahan Griya Permata Indah Cluster Anggrek Blok H Nomor 27 Belakang Masjid';
        const baris = [detail, ...PENDEK, 'Kalimantan Utara', 'Keterangan tambahan alamat'];

        expect(ukuranAlamat(baris)).toBe('terkecil');
    });

    it('banyak baris pendek juga mengecil karena tinggi kartu terbatas', () => {
        const baris = ['A', 'B', 'C', 'D', 'E', 'F', 'G'];

        expect(ukuranAlamat(baris)).not.toBe('normal');
    });
});
