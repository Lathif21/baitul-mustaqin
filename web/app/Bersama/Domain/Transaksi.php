<?php

namespace App\Bersama\Domain;

/**
 * Port untuk use case yang menulis beberapa baris sekaligus: semua perubahan tersimpan, atau
 * tidak ada sama sekali bila pekerjaan melempar error.
 */
interface Transaksi
{
    /**
     * @template T
     *
     * @param  callable(): T  $pekerjaan
     * @return T
     */
    public function jalankan(callable $pekerjaan): mixed;
}
