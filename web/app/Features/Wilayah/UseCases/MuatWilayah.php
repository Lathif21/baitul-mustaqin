<?php

namespace App\Features\Wilayah\UseCases;

use App\Bersama\Domain\Transaksi;
use App\Features\Wilayah\Domain\KodeWilayah;
use App\Features\Wilayah\Domain\RepositoriWilayah;
use App\Features\Wilayah\Domain\Wilayah;

/** Memuat data wilayah Kemendagri (WIL-01); seluruh muatan tersimpan atau tidak sama sekali. */
final readonly class MuatWilayah
{
    public function __construct(
        private RepositoriWilayah $repositori,
        private Transaksi $transaksi,
    ) {}

    /**
     * @param  iterable<array{kode: string, nama: string}>  $baris  urut dari tingkat atas
     * @return int jumlah wilayah yang dimuat
     */
    public function jalankan(iterable $baris, int $ukuranKelompok = 1000): int
    {
        return $this->transaksi->jalankan(
            fn () => $this->simpanPerKelompok($baris, $ukuranKelompok),
        );
    }

    /** @param iterable<array{kode: string, nama: string}> $baris */
    private function simpanPerKelompok(iterable $baris, int $ukuranKelompok): int
    {
        $jumlah = 0;
        $kelompok = [];
        foreach ($baris as $satuBaris) {
            $kode = KodeWilayah::dari($satuBaris['kode']);
            $kelompok[] = new Wilayah($kode, trim($satuBaris['nama']));
            $jumlah++;
            if (count($kelompok) === $ukuranKelompok) {
                $this->repositori->simpanBanyak($kelompok);
                $kelompok = [];
            }
        }
        if ($kelompok !== []) {
            $this->repositori->simpanBanyak($kelompok);
        }

        return $jumlah;
    }
}
