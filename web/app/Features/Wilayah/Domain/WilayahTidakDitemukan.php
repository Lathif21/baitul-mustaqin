<?php

namespace App\Features\Wilayah\Domain;

use App\Bersama\Domain\KesalahanDomain;

final class WilayahTidakDitemukan extends KesalahanDomain
{
    public function kode(): string
    {
        return 'wilayah_tidak_ditemukan';
    }
}
