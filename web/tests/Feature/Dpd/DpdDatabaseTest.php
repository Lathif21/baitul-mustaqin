<?php

use App\Features\Dpd\Domain\DpdSudahAda;
use App\Features\Dpd\Domain\RepositoriDpd;
use App\Features\Dpd\UseCases\BuatDpd;
use App\Features\Wilayah\Domain\KodeWilayah;
use Illuminate\Database\QueryException;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\DB;

uses(RefreshDatabase::class);

beforeEach(function () {
    $wilayah = fn (string $kode, string $nama, string $tingkat, ?string $induk) => [
        'kode' => $kode, 'nama' => $nama, 'tingkat' => $tingkat, 'kode_induk' => $induk,
    ];
    DB::table('wilayah')->insert([
        $wilayah('35', 'Jawa Timur', 'provinsi', null),
        $wilayah('3507', 'Kabupaten Malang', 'kabkota', '35'),
        $wilayah('350701', 'Donomulyo', 'kecamatan', '3507'),
    ]);
});

describe('WIL-03 satu DPD per kab/kota di database', function () {
    it('menyimpan DPD baru dengan ID UUIDv7', function () {
        $dpd = app(BuatDpd::class)->jalankan(KodeWilayah::dari('3507'));

        $tersimpan = DB::table('dpd')->where('id', $dpd->id)->first();
        expect($tersimpan->kode_kabkota)->toBe('3507')
            ->and($tersimpan->nama)->toBe('DPD Kabupaten Malang')
            ->and($dpd->id[14])->toBe('7');
    });

    it('menolak DPD kedua untuk kab/kota yang sama', function () {
        app(BuatDpd::class)->jalankan(KodeWilayah::dari('3507'));

        expect(fn () => app(BuatDpd::class)->jalankan(KodeWilayah::dari('3507')))
            ->toThrow(DpdSudahAda::class);
    });

    it('menolak DPD kedua walau pengecekan aplikasi terlewati', function () {
        $repositori = app(RepositoriDpd::class);
        $repositori->buat(KodeWilayah::dari('3507'), 'DPD Kabupaten Malang');

        expect(fn () => $repositori->buat(KodeWilayah::dari('3507'), 'DPD Ganda'))
            ->toThrow(DpdSudahAda::class);
        expect(DB::table('dpd')->count())->toBe(1);
    });

    it('menolak DPD untuk kode yang bukan kab/kota langsung di database', function () {
        $sisip = fn () => DB::table('dpd')->insert([
            'id' => '01900000-0000-7000-8000-000000000001',
            'kode_kabkota' => '350701',
            'nama' => 'DPD Salah',
        ]);

        expect($sisip)->toThrow(QueryException::class);
    });
});
