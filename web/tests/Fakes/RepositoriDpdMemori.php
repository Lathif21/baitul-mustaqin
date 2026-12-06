<?php

namespace Tests\Fakes;

use App\Features\Dpd\Domain\Dpd;
use App\Features\Dpd\Domain\RepositoriDpd;
use App\Features\Wilayah\Domain\KodeWilayah;

final class RepositoriDpdMemori implements RepositoriDpd
{
    /** @var array<string, Dpd> */
    public array $dpd = [];

    public function adaUntuk(KodeWilayah $kodeKabkota): bool
    {
        return isset($this->dpd[$kodeKabkota->nilai()]);
    }

    public function buat(KodeWilayah $kodeKabkota, string $nama): Dpd
    {
        $id = sprintf('00000000-0000-7000-8000-%012d', count($this->dpd) + 1);

        return $this->dpd[$kodeKabkota->nilai()] = new Dpd($id, $kodeKabkota, $nama);
    }
}
