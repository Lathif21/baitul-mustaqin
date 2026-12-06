<?php

namespace App\Features\Wilayah\Infrastructure;

use App\Features\Wilayah\Domain\RepositoriWilayah;
use Illuminate\Support\ServiceProvider;

final class WilayahServiceProvider extends ServiceProvider
{
    /** @var array<class-string, class-string> */
    public array $bindings = [
        RepositoriWilayah::class => RepositoriWilayahEloquent::class,
    ];
}
