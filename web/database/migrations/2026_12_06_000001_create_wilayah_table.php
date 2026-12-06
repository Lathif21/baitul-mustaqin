<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Schema;

/** Wilayah Kemendagri (WIL-01, D-11): kode tanpa titik sebagai primary key, bukan UUID. */
return new class extends Migration
{
    public function up(): void
    {
        Schema::create('wilayah', function (Blueprint $table) {
            $table->text('kode')->primary();
            $table->text('nama');
            $table->enum('tingkat', ['provinsi', 'kabkota', 'kecamatan', 'desa']);
            $table->text('kode_induk')->nullable()->index();
            $table->timestampsTz();
        });

        // Terpisah dari create: foreign key ke tabel sendiri butuh primary key yang sudah ada.
        Schema::table('wilayah', function (Blueprint $table) {
            $table->foreign('kode_induk')->references('kode')->on('wilayah');
            // Target foreign key komposit dpd(kode_kabkota, tingkat).
            $table->unique(['kode', 'tingkat']);
        });

        DB::statement(<<<'SQL'
            ALTER TABLE wilayah ADD CONSTRAINT wilayah_kode_cocok_tingkat CHECK (
                (tingkat = 'provinsi' AND kode ~ '^[0-9]{2}$' AND kode_induk IS NULL)
                OR (tingkat = 'kabkota' AND kode ~ '^[0-9]{4}$' AND kode_induk = left(kode, 2))
                OR (tingkat = 'kecamatan' AND kode ~ '^[0-9]{6}$' AND kode_induk = left(kode, 4))
                OR (tingkat = 'desa' AND kode ~ '^[0-9]{10}$' AND kode_induk = left(kode, 6))
            )
            SQL);
    }

    public function down(): void
    {
        Schema::dropIfExists('wilayah');
    }
};
