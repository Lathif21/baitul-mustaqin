<?php

use App\Features\Wilayah\Domain\KodeWilayah;
use App\Features\Wilayah\Domain\KodeWilayahTidakValid;
use App\Features\Wilayah\UseCases\MuatWilayah;
use Tests\Fakes\RepositoriWilayahMemori;
use Tests\Fakes\TransaksiLangsung;

function muatWilayah(RepositoriWilayahMemori $repositori): MuatWilayah
{
    return new MuatWilayah($repositori, new TransaksiLangsung);
}

describe('WIL-01 muat wilayah', function () {
    it('menyimpan setiap baris sebagai wilayah dengan kode tanpa titik', function () {
        $repositori = new RepositoriWilayahMemori;

        $jumlah = muatWilayah($repositori)->jalankan([
            ['kode' => '35', 'nama' => 'Jawa Timur'],
            ['kode' => '35.17', 'nama' => 'Kabupaten Contoh'],
        ]);

        expect($jumlah)->toBe(2)
            ->and($repositori->temukan(KodeWilayah::dari('3517'))->nama)->toBe('Kabupaten Contoh');
    });

    it('menyimpan dalam kelompok agar data besar tidak dimuat sekaligus', function () {
        $repositori = new RepositoriWilayahMemori;
        $baris = array_map(
            fn (int $nomor) => ['kode' => sprintf('35%02d', $nomor), 'nama' => "Kab $nomor"],
            range(1, 25),
        );

        muatWilayah($repositori)->jalankan($baris, ukuranKelompok: 10);

        expect($repositori->kelompok)->toBe([10, 10, 5]);
    });

    it('menolak seluruh muatan bila ada kode yang tidak valid', function () {
        $baris = [['kode' => '35', 'nama' => 'Jawa Timur'], ['kode' => '3x', 'nama' => 'Salah']];

        expect(fn () => muatWilayah(new RepositoriWilayahMemori)->jalankan($baris))
            ->toThrow(KodeWilayahTidakValid::class);
    });
});
