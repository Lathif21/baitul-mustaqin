<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

/**
 * DPD, satu per kab/kota (WIL-03, D-16). Kolom `tingkat` selalu 'kabkota' dan menjadi bagian
 * foreign key komposit ke wilayah(kode, tingkat), sehingga database sendiri menjamin kode DPD
 * adalah kab/kota.
 */
return new class extends Migration
{
    public function up(): void
    {
        Schema::create('dpd', function (Blueprint $table) {
            $table->uuid('id')->primary();
            $table->text('kode_kabkota')->unique();
            $table->string('tingkat')->default('kabkota');
            $table->text('nama');
            $table->timestampsTz();

            $table->foreign(['kode_kabkota', 'tingkat'])
                ->references(['kode', 'tingkat'])
                ->on('wilayah');
        });

        DB::statement(
            "ALTER TABLE dpd ADD CONSTRAINT dpd_tingkat_kabkota CHECK (tingkat = 'kabkota')"
        );
    }

    public function down(): void
    {
        Schema::dropIfExists('dpd');
    }
};
