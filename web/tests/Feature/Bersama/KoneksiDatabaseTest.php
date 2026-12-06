<?php

use Illuminate\Support\Facades\DB;

describe('Koneksi PostgreSQL (clean-code.md: simpan UTC, tampilkan WIB)', function () {
    it('memakai zona waktu UTC apa pun zona waktu server database', function () {
        expect(DB::selectOne('show timezone')->TimeZone)->toBe('UTC');
    });

    it('membaca waktu tanpa offset sebagai UTC', function () {
        $waktu = DB::selectOne("select to_char(timestamptz '2027-01-31 03:00:00' at time zone 'UTC',
            'HH24:MI') as jam");

        expect($waktu->jam)->toBe('03:00');
    });
});
