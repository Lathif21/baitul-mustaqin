<?php

use App\Bersama\Infrastructure\ModelDasar;
use Carbon\CarbonImmutable;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

uses(RefreshDatabase::class);

class ContohModel extends ModelDasar
{
    protected $table = 'contoh_model_dasar';

    protected $fillable = ['nama'];
}

beforeEach(function () {
    Schema::create('contoh_model_dasar', function (Blueprint $table) {
        $table->uuid('id')->primary();
        $table->text('nama');
        $table->timestampsTz();
    });
});

describe('ModelDasar (konvensi model, 03-data-model.md)', function () {
    it('membuat primary key UUIDv7', function () {
        $model = ContohModel::create(['nama' => 'contoh']);

        $uuidVersi7 = '/^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/';

        expect($model->id)->toMatch($uuidVersi7);
    });

    it('menyimpan waktu sebagai timestamptz dalam UTC', function () {
        CarbonImmutable::setTestNow('2027-01-31 03:00:00');
        ContohModel::create(['nama' => 'contoh']);

        $tipe = DB::selectOne(
            "select data_type from information_schema.columns
             where table_name = 'contoh_model_dasar' and column_name = 'created_at'"
        );
        $tersimpan = DB::selectOne(
            "select to_char(created_at at time zone 'UTC', 'YYYY-MM-DD HH24:MI') as waktu
             from contoh_model_dasar"
        );

        expect($tipe->data_type)->toBe('timestamp with time zone')
            ->and($tersimpan->waktu)->toBe('2027-01-31 03:00');
    });

    it('membaca waktu sebagai CarbonImmutable', function () {
        $model = ContohModel::create(['nama' => 'contoh'])->fresh();

        expect($model?->created_at)->toBeInstanceOf(CarbonImmutable::class);
    });
});
