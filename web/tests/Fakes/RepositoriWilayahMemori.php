<?php

namespace Tests\Fakes;

use App\Features\Wilayah\Domain\KodeWilayah;
use App\Features\Wilayah\Domain\RepositoriWilayah;
use App\Features\Wilayah\Domain\Wilayah;
use App\Features\Wilayah\Domain\WilayahTidakDitemukan;

final class RepositoriWilayahMemori implements RepositoriWilayah
{
    /** @var array<string, Wilayah> */
    public array $wilayah = [];

    /** @var list<int> ukuran setiap kelompok yang disimpan */
    public array $kelompok = [];

    public function simpanBanyak(array $daftar): void
    {
        $this->kelompok[] = count($daftar);
        foreach ($daftar as $wilayah) {
            $this->wilayah[$wilayah->kode->nilai()] = $wilayah;
        }
    }

    public function temukan(KodeWilayah $kode): Wilayah
    {
        return $this->wilayah[$kode->nilai()] ?? throw new WilayahTidakDitemukan;
    }
}
