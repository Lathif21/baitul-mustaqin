<?php

use App\Bersama\Infrastructure\BersamaServiceProvider;
use App\Features\Dpd\Infrastructure\DpdServiceProvider;
use App\Features\Wilayah\Infrastructure\WilayahServiceProvider;
use App\Providers\AppServiceProvider;
use App\Providers\FortifyServiceProvider;

return [
    BersamaServiceProvider::class,
    WilayahServiceProvider::class,
    DpdServiceProvider::class,
    AppServiceProvider::class,
    FortifyServiceProvider::class,
];
