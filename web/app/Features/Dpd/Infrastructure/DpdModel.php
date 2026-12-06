<?php

namespace App\Features\Dpd\Infrastructure;

use App\Bersama\Infrastructure\ModelDasar;

/**
 * @property string $id
 * @property string $kode_kabkota
 * @property string $nama
 */
final class DpdModel extends ModelDasar
{
    protected $table = 'dpd';

    /** @var list<string> */
    protected $fillable = ['kode_kabkota', 'nama'];
}
