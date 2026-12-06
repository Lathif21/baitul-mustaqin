<?php

namespace Database\Seeders;

use App\Features\Wilayah\Infrastructure\BerkasWilayahCsv;
use App\Features\Wilayah\UseCases\MuatWilayah;
use Illuminate\Database\Seeder;

/**
 * Memuat wilayah Kemendagri (WIL-01). Aman dijalankan ulang: nama diperbarui, kode tidak pernah
 * dihapus. Sumber dan cara memperbarui: database/data/README.md.
 */
final class WilayahSeeder extends Seeder
{
    public function run(MuatWilayah $muatWilayah): void
    {
        $berkas = new BerkasWilayahCsv(database_path('data/wilayah-kepmendagri-2025.csv'));
        $jumlah = $muatWilayah->jalankan($berkas);

        $this->command->info("{$jumlah} wilayah dimuat.");
    }
}
