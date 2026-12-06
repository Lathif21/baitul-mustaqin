<?php

namespace App\Features\Dpd\UseCases;

use App\Features\Dpd\Domain\BukanKabkota;
use App\Features\Dpd\Domain\Dpd;
use App\Features\Dpd\Domain\DpdSudahAda;
use App\Features\Dpd\Domain\RepositoriDpd;
use App\Features\Wilayah\Domain\KodeWilayah;
use App\Features\Wilayah\Domain\RepositoriWilayah;
use App\Features\Wilayah\Domain\Tingkat;

/**
 * Membuat DPD untuk satu kab/kota (WIL-03, D-48). Dipanggil Admin saat membuat akun DPD pertama
 * untuk kab/kota itu; nama bawaan "DPD <nama kab/kota>".
 */
final readonly class BuatDpd
{
    public function __construct(
        private RepositoriWilayah $wilayah,
        private RepositoriDpd $dpd,
    ) {}

    public function jalankan(KodeWilayah $kodeKabkota): Dpd
    {
        $kabkota = $this->wilayah->temukan($kodeKabkota);
        if ($kabkota->tingkat() !== Tingkat::Kabkota) {
            throw new BukanKabkota;
        }
        if ($this->dpd->adaUntuk($kodeKabkota)) {
            throw new DpdSudahAda;
        }

        return $this->dpd->buat($kodeKabkota, "DPD {$kabkota->nama}");
    }
}
