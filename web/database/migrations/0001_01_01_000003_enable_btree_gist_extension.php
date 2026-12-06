<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Support\Facades\DB;

/**
 * btree_gist dibutuhkan exclusion constraint kedatangan yang tidak boleh tumpang tindih
 * (03-data-model.md). Ekstensi ini "trusted", jadi pemilik database boleh memasangnya.
 */
return new class extends Migration
{
    public function up(): void
    {
        DB::statement('CREATE EXTENSION IF NOT EXISTS btree_gist');
    }

    public function down(): void
    {
        DB::statement('DROP EXTENSION IF EXISTS btree_gist');
    }
};
