<?php

namespace App\Features\Dpd\Domain;

use App\Bersama\Domain\KesalahanDomain;

final class DpdSudahAda extends KesalahanDomain
{
    public function kode(): string
    {
        return 'dpd_sudah_ada';
    }
}
