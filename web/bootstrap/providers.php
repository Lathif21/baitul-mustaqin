<?php

use App\Bersama\Infrastructure\BersamaServiceProvider;
use App\Providers\AppServiceProvider;
use App\Providers\FortifyServiceProvider;

return [
    BersamaServiceProvider::class,
    AppServiceProvider::class,
    FortifyServiceProvider::class,
];
