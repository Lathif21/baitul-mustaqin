<?php

namespace App\Features\Wilayah\Domain;

interface RepositoriWilayah
{
    /**
     * Menambah wilayah baru dan memperbarui nama wilayah yang sudah ada, berdasarkan kode.
     * Wilayah yang tidak ada di daftar tidak dihapus, karena kodenya mungkin sudah dipakai
     * (WIL-01).
     *
     * @param  list<Wilayah>  $daftar  induk selalu ada di daftar ini atau sudah tersimpan
     */
    public function simpanBanyak(array $daftar): void;

    /** @throws WilayahTidakDitemukan */
    public function temukan(KodeWilayah $kode): Wilayah;
}
