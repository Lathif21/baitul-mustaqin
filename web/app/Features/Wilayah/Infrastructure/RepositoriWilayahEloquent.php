<?php

namespace App\Features\Wilayah\Infrastructure;

use App\Features\Wilayah\Domain\KodeWilayah;
use App\Features\Wilayah\Domain\RepositoriWilayah;
use App\Features\Wilayah\Domain\Wilayah;
use App\Features\Wilayah\Domain\WilayahTidakDitemukan;

final class RepositoriWilayahEloquent implements RepositoriWilayah
{
    public function simpanBanyak(array $daftar): void
    {
        WilayahModel::query()->upsert(
            array_map(fn (Wilayah $wilayah) => $this->keBaris($wilayah), $daftar),
            uniqueBy: ['kode'],
            update: ['nama', 'updated_at'],
        );
    }

    public function temukan(KodeWilayah $kode): Wilayah
    {
        $model = WilayahModel::query()->find($kode->nilai()) ?? throw new WilayahTidakDitemukan;

        return new Wilayah(KodeWilayah::dari($model->kode), $model->nama);
    }

    /** @return array{kode: string, nama: string, tingkat: string, kode_induk: ?string} */
    private function keBaris(Wilayah $wilayah): array
    {
        return [
            'kode' => $wilayah->kode->nilai(),
            'nama' => $wilayah->nama,
            'tingkat' => $wilayah->tingkat()->value,
            'kode_induk' => $wilayah->kode->induk()?->nilai(),
        ];
    }
}
