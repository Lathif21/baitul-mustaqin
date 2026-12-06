<?php

namespace App\Features\Wilayah\Infrastructure;

use Generator;
use IteratorAggregate;
use RuntimeException;

/**
 * Membaca CSV `kode,nama` (web/database/data/README.md) baris demi baris, tanpa memuat seluruh
 * berkas ke memori.
 *
 * @implements IteratorAggregate<int, array{kode: string, nama: string}>
 */
final readonly class BerkasWilayahCsv implements IteratorAggregate
{
    public function __construct(private string $path) {}

    public function getIterator(): Generator
    {
        $berkas = @fopen($this->path, 'r') ?: throw new RuntimeException(
            "Berkas data wilayah tidak bisa dibuka: {$this->path}"
        );
        try {
            fgetcsv($berkas, escape: '');
            while (($baris = fgetcsv($berkas, escape: '')) !== false) {
                if (count($baris) === 2) {
                    yield ['kode' => (string) $baris[0], 'nama' => (string) $baris[1]];
                }
            }
        } finally {
            fclose($berkas);
        }
    }
}
