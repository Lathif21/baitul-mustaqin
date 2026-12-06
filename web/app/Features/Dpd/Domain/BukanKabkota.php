<?php

namespace App\Features\Dpd\Domain;

use App\Bersama\Domain\KesalahanDomain;

final class BukanKabkota extends KesalahanDomain
{
    public function kode(): string
    {
        return 'bukan_kabkota';
    }
}
