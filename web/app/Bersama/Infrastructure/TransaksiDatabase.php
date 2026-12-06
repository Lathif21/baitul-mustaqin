<?php

namespace App\Bersama\Infrastructure;

use App\Bersama\Domain\Transaksi;
use Illuminate\Database\ConnectionInterface;

final readonly class TransaksiDatabase implements Transaksi
{
    public function __construct(private ConnectionInterface $koneksi) {}

    public function jalankan(callable $pekerjaan): mixed
    {
        return $this->koneksi->transaction($pekerjaan(...));
    }
}
