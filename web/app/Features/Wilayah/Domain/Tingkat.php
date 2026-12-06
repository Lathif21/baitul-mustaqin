<?php

namespace App\Features\Wilayah\Domain;

enum Tingkat: string
{
    case Provinsi = 'provinsi';
    case Kabkota = 'kabkota';
    case Kecamatan = 'kecamatan';
    case Desa = 'desa';
}
