<?php

use App\Features\Wilayah\Domain\KodeWilayah;
use App\Features\Wilayah\Domain\KodeWilayahTidakValid;
use App\Features\Wilayah\Domain\Tingkat;

describe('WIL-01 kode wilayah Kemendagri', function () {
    it('menyimpan kode tanpa titik', function () {
        expect(KodeWilayah::dari('35.17.01.2001')->nilai())->toBe('3517012001');
    });

    it('menentukan tingkat dari panjang kode', function (string $kode, Tingkat $tingkat) {
        expect(KodeWilayah::dari($kode)->tingkat())->toBe($tingkat);
    })->with([
        'provinsi' => ['35', Tingkat::Provinsi],
        'kab/kota' => ['3517', Tingkat::Kabkota],
        'kecamatan' => ['351701', Tingkat::Kecamatan],
        'desa/kelurahan' => ['3517012001', Tingkat::Desa],
    ]);

    it('menurunkan kode induk satu tingkat di atasnya', function (string $kode, string $induk) {
        expect(KodeWilayah::dari($kode)->induk()?->nilai())->toBe($induk);
    })->with([
        'desa ke kecamatan' => ['3517012001', '351701'],
        'kecamatan ke kab/kota' => ['351701', '3517'],
        'kab/kota ke provinsi' => ['3517', '35'],
    ]);

    it('tidak punya induk untuk provinsi', function () {
        expect(KodeWilayah::dari('35')->induk())->toBeNull();
    });

    it('menolak kode yang bukan kode wilayah', function (string $kode) {
        expect(fn () => KodeWilayah::dari($kode))
            ->toThrow(KodeWilayahTidakValid::class);
    })->with(['', '3', '351', '35170120', '35a7', '351701200123']);

    it('memberi kode kesalahan yang stabil', function () {
        expect((new KodeWilayahTidakValid)->kode())->toBe('kode_wilayah_tidak_valid');
    });
});
