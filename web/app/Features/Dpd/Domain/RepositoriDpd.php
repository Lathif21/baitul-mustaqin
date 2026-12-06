<?php

namespace App\Features\Dpd\Domain;

use App\Features\Wilayah\Domain\KodeWilayah;

interface RepositoriDpd
{
    public function adaUntuk(KodeWilayah $kodeKabkota): bool;

    /** @throws DpdSudahAda bila DPD untuk kab/kota itu tersimpan lebih dulu oleh proses lain */
    public function buat(KodeWilayah $kodeKabkota, string $nama): Dpd;
}
