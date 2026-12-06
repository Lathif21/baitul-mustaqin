<?php

use App\Features\Dpd\Domain\BukanKabkota;
use App\Features\Dpd\Domain\DpdSudahAda;
use App\Features\Dpd\UseCases\BuatDpd;
use App\Features\Wilayah\Domain\KodeWilayah;
use App\Features\Wilayah\Domain\Wilayah;
use App\Features\Wilayah\Domain\WilayahTidakDitemukan;
use Tests\Fakes\RepositoriDpdMemori;
use Tests\Fakes\RepositoriWilayahMemori;

beforeEach(function () {
    $this->wilayah = new RepositoriWilayahMemori;
    $this->wilayah->simpanBanyak([
        new Wilayah(KodeWilayah::dari('35'), 'Jawa Timur'),
        new Wilayah(KodeWilayah::dari('3507'), 'Kabupaten Malang'),
        new Wilayah(KodeWilayah::dari('350701'), 'Donomulyo'),
    ]);
    $this->dpd = new RepositoriDpdMemori;
    $this->buatDpd = new BuatDpd($this->wilayah, $this->dpd);
});

describe('WIL-03 satu DPD per kab/kota', function () {
    it('membuat DPD untuk kab/kota dengan nama bawaan dari wilayahnya', function () {
        $dpd = $this->buatDpd->jalankan(KodeWilayah::dari('3507'));

        expect($dpd->nama)->toBe('DPD Kabupaten Malang')
            ->and($dpd->kodeKabkota->nilai())->toBe('3507');
    });

    it('menolak DPD kedua untuk kab/kota yang sama', function () {
        $this->buatDpd->jalankan(KodeWilayah::dari('3507'));

        expect(fn () => $this->buatDpd->jalankan(KodeWilayah::dari('3507')))
            ->toThrow(DpdSudahAda::class);
        expect($this->dpd->dpd)->toHaveCount(1);
    });

    it('menolak wilayah yang bukan kab/kota', function (string $kode) {
        expect(fn () => $this->buatDpd->jalankan(KodeWilayah::dari($kode)))
            ->toThrow(BukanKabkota::class);
    })->with(['provinsi' => '35', 'kecamatan' => '350701']);

    it('menolak kode kab/kota yang tidak ada di data wilayah', function () {
        expect(fn () => $this->buatDpd->jalankan(KodeWilayah::dari('3599')))
            ->toThrow(WilayahTidakDitemukan::class);
    });

    it('memberi kode kesalahan yang stabil', function () {
        expect((new DpdSudahAda)->kode())->toBe('dpd_sudah_ada')
            ->and((new BukanKabkota)->kode())->toBe('bukan_kabkota');
    });
});
