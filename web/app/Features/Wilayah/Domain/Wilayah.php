<?php

namespace App\Features\Wilayah\Domain;

final readonly class Wilayah
{
    public function __construct(
        public KodeWilayah $kode,
        public string $nama,
    ) {}

    public function tingkat(): Tingkat
    {
        return $this->kode->tingkat();
    }
}
