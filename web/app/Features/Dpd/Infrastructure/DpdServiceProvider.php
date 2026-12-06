<?php

namespace App\Features\Dpd\Infrastructure;

use App\Features\Dpd\Domain\RepositoriDpd;
use Illuminate\Support\ServiceProvider;

final class DpdServiceProvider extends ServiceProvider
{
    /** @var array<class-string, class-string> */
    public array $bindings = [
        RepositoriDpd::class => RepositoriDpdEloquent::class,
    ];
}
