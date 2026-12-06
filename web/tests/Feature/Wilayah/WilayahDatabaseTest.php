<?php

use App\Features\Wilayah\Infrastructure\BerkasWilayahCsv;
use App\Features\Wilayah\UseCases\MuatWilayah;
use Illuminate\Database\QueryException;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\DB;

uses(RefreshDatabase::class);

/** @param list<string> $baris */
function muatCsvWilayah(array $baris): int
{
    $berkas = tempnam(sys_get_temp_dir(), 'wilayah');
    file_put_contents($berkas, implode("\n", ['kode,nama', ...$baris])."\n");

    return app(MuatWilayah::class)->jalankan(new BerkasWilayahCsv($berkas));
}

function wilayahTersimpan(string $kode): ?object
{
    return DB::table('wilayah')->where('kode', $kode)->first();
}

describe('WIL-01 seeder wilayah', function () {
    it('memuat wilayah dari berkas beserta tingkat dan induknya', function () {
        muatCsvWilayah(['35,Jawa Timur', '3507,Kabupaten Malang', '350701,Donomulyo',
            '3507012001,Tulungrejo']);

        $desa = wilayahTersimpan('3507012001');
        expect(DB::table('wilayah')->count())->toBe(4)
            ->and($desa->tingkat)->toBe('desa')
            ->and($desa->kode_induk)->toBe('350701')
            ->and(wilayahTersimpan('35')->kode_induk)->toBeNull();
    });

    it('memperbarui nama tanpa mengubah kode dan tanpa menghapus kode lama', function () {
        muatCsvWilayah(['35,Jawa Timur', '3507,Kab Malang', '350701,Donomulyo']);

        muatCsvWilayah(['35,Jawa Timur', '3507,Kabupaten Malang']);

        expect(wilayahTersimpan('3507')->nama)->toBe('Kabupaten Malang')
            ->and(wilayahTersimpan('350701'))->not->toBeNull()
            ->and(DB::table('wilayah')->count())->toBe(3);
    });

    it('membaca nama yang berisi koma dari CSV', function () {
        muatCsvWilayah(['12,Sumatera Utara', '1207,Kabupaten Deli Serdang', '120728,Lubuk Pakam',
            '1207281007,"Lubuk Pakam I,II"']);

        expect(wilayahTersimpan('1207281007')->nama)->toBe('Lubuk Pakam I,II');
    });

    it('menolak muatan yang induknya tidak ada', function () {
        expect(fn () => muatCsvWilayah(['3507,Kabupaten Malang']))->toThrow(QueryException::class);
        expect(DB::table('wilayah')->count())->toBe(0);
    });
});

describe('Integritas tabel wilayah (database.md)', function () {
    it('menolak tingkat yang tidak cocok dengan panjang kode', function () {
        $sisip = fn () => DB::table('wilayah')
            ->insert(['kode' => '35', 'nama' => 'Jawa Timur', 'tingkat' => 'kabkota']);

        expect($sisip)->toThrow(QueryException::class);
    });
});
