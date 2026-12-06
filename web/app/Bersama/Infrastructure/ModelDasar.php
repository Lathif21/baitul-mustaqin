<?php

namespace App\Bersama\Infrastructure;

use Illuminate\Database\Eloquent\Concerns\HasUuids;
use Illuminate\Database\Eloquent\Model;

/**
 * Dasar setiap model Eloquent fitur (03-data-model.md): primary key UUIDv7 dan waktu
 * `timestamptz` dengan offset. Tanggal dibaca sebagai CarbonImmutable lewat `Date::use` di
 * AppServiceProvider. Turunannya wajib menyetel `$table` karena pluralisasi bawaan Laravel
 * berbahasa Inggris; tes arsitektur memeriksanya.
 */
abstract class ModelDasar extends Model
{
    use HasUuids;

    protected $dateFormat = 'Y-m-d H:i:sP';
}
