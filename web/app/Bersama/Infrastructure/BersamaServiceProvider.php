<?php

namespace App\Bersama\Infrastructure;

use App\Bersama\Domain\Transaksi;
use Illuminate\Support\ServiceProvider;

/** Menghubungkan port bersama ke adapternya. Setiap fitur punya provider serupa. */
final class BersamaServiceProvider extends ServiceProvider
{
    /** @var array<class-string, class-string> */
    public array $bindings = [
        Transaksi::class => TransaksiDatabase::class,
    ];
}
