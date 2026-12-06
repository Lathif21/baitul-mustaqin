<?php

namespace App\Features\Dpd\Infrastructure;

use App\Features\Dpd\Domain\Dpd;
use App\Features\Dpd\Domain\DpdSudahAda;
use App\Features\Dpd\Domain\RepositoriDpd;
use App\Features\Wilayah\Domain\KodeWilayah;
use Illuminate\Database\ConnectionInterface;
use Illuminate\Database\UniqueConstraintViolationException;

final readonly class RepositoriDpdEloquent implements RepositoriDpd
{
    public function __construct(private ConnectionInterface $koneksi) {}

    public function adaUntuk(KodeWilayah $kodeKabkota): bool
    {
        return DpdModel::query()->where('kode_kabkota', $kodeKabkota->nilai())->exists();
    }

    public function buat(KodeWilayah $kodeKabkota, string $nama): Dpd
    {
        try {
            // Savepoint: pelanggaran unik tidak membatalkan transaksi yang lebih luar.
            $model = $this->koneksi->transaction(fn () => DpdModel::query()->create([
                'kode_kabkota' => $kodeKabkota->nilai(),
                'nama' => $nama,
            ]));
        } catch (UniqueConstraintViolationException) {
            throw new DpdSudahAda;
        }

        return new Dpd($model->id, $kodeKabkota, $model->nama);
    }
}
