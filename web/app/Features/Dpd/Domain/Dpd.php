<?php

namespace App\Features\Dpd\Domain;

use App\Features\Wilayah\Domain\KodeWilayah;

/** Pengurus daerah, satu per kab/kota (D-16, WIL-03). */
final readonly class Dpd
{
    public function __construct(
        public string $id,
        public KodeWilayah $kodeKabkota,
        public string $nama,
    ) {}
}
