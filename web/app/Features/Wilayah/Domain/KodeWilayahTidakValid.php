<?php

namespace App\Features\Wilayah\Domain;

use App\Bersama\Domain\KesalahanDomain;

final class KodeWilayahTidakValid extends KesalahanDomain
{
    public function kode(): string
    {
        return 'kode_wilayah_tidak_valid';
    }
}
