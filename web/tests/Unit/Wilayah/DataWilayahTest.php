<?php

use App\Features\Wilayah\Infrastructure\BerkasWilayahCsv;

// Memeriksa berkas data yang di-commit terhadap total Kepmendagri No. 300.2.2-2430 Tahun 2025,
// agar konversi yang rusak tidak lolos (web/database/data/README.md).

function dataWilayahKepmendagri(): array
{
    static $baris = null;

    return $baris ??= iterator_to_array(
        new BerkasWilayahCsv(__DIR__.'/../../../database/data/wilayah-kepmendagri-2025.csv'),
        false,
    );
}

describe('WIL-01 data wilayah Kepmendagri 2025', function () {
    it('berisi jumlah wilayah per tingkat sesuai keputusan', function () {
        $perPanjangKode = array_count_values(
            array_map(fn (array $baris) => strlen($baris['kode']), dataWilayahKepmendagri()),
        );
        ksort($perPanjangKode);

        expect($perPanjangKode)->toBe([2 => 38, 4 => 514, 6 => 7285, 10 => 83762]);
    });

    it('tidak punya kode ganda', function () {
        $kode = array_column(dataWilayahKepmendagri(), 'kode');

        expect(count(array_unique($kode)))->toBe(count($kode));
    });

    it('menempatkan induk sebelum anaknya dan setiap induk ada', function () {
        $sudahAda = [];
        $tanpaInduk = [];
        foreach (dataWilayahKepmendagri() as ['kode' => $kode]) {
            $induk = substr($kode, 0, match (strlen($kode)) {
                10 => 6, 6 => 4, default => 2
            });
            if (strlen($kode) > 2 && ! isset($sudahAda[$induk])) {
                $tanpaInduk[] = $kode;
            }
            $sudahAda[$kode] = true;
        }

        expect($tanpaInduk)->toBe([]);
    });
});
