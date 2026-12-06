<?php

namespace Tests\Fakes;

use App\Bersama\Domain\Transaksi;

/** Menjalankan pekerjaan langsung, untuk tes use case tanpa database. */
final class TransaksiLangsung implements Transaksi
{
    public int $jumlahDijalankan = 0;

    public function jalankan(callable $pekerjaan): mixed
    {
        $this->jumlahDijalankan++;

        return $pekerjaan();
    }
}
