<?php

use App\Bersama\Domain\Transaksi;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\Facades\DB;

uses(RefreshDatabase::class);

function simpanCache(string $kunci): void
{
    DB::table('cache')->insert(['key' => $kunci, 'value' => 'x', 'expiration' => 0]);
}

describe('Transaksi (port use case, laravel.md)', function () {
    it('menyimpan semua perubahan bila pekerjaan selesai', function () {
        app(Transaksi::class)->jalankan(function () {
            simpanCache('a');
            simpanCache('b');
        });

        expect(DB::table('cache')->count())->toBe(2);
    });

    it('membatalkan semua perubahan bila pekerjaan gagal', function () {
        $pekerjaanGagal = function () {
            simpanCache('a');
            throw new RuntimeException('gagal di tengah');
        };

        expect(fn () => app(Transaksi::class)->jalankan($pekerjaanGagal))
            ->toThrow(RuntimeException::class);
        expect(DB::table('cache')->count())->toBe(0);
    });

    it('mengembalikan hasil pekerjaan', function () {
        expect(app(Transaksi::class)->jalankan(fn () => 42))->toBe(42);
    });
});
