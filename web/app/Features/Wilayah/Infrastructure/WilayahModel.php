<?php

namespace App\Features\Wilayah\Infrastructure;

use App\Bersama\Infrastructure\ModelDasar;

/**
 * Baris tabel wilayah. Primary key kode Kemendagri, bukan UUID (03-data-model.md).
 *
 * @property string $kode
 * @property string $nama
 */
final class WilayahModel extends ModelDasar
{
    protected $table = 'wilayah';

    protected $primaryKey = 'kode';

    protected $keyType = 'string';

    public $incrementing = false;

    /** @var list<string> */
    protected $fillable = ['kode', 'nama', 'tingkat', 'kode_induk'];

    /**
     * Kode berasal dari Kemendagri, tidak dibuat sebagai UUID.
     *
     * @return list<string>
     */
    public function uniqueIds(): array
    {
        return [];
    }
}
