<?php

use App\Bersama\Infrastructure\ModelDasar;
use Illuminate\Database\Eloquent\Model;

// Aturan dari .claude/rules/architecture.md, laravel.md, dan 03-data-model.md. Ditulis sebagai
// pemindaian berkas agar tetap berlaku saat folder fitur belum atau baru sebagian ada.

const FOLDER_APP = __DIR__.'/../../app';

/** @return list<string> path relatif terhadap app/, dengan `/` */
function berkasPhp(string $pola): array
{
    $hasil = [];
    $iterator = new RecursiveIteratorIterator(new RecursiveDirectoryIterator(FOLDER_APP));
    foreach ($iterator as $berkas) {
        $relatif = str_replace('\\', '/', substr($berkas->getPathname(), strlen(FOLDER_APP) + 1));
        if ($berkas->isFile() && preg_match($pola, $relatif)) {
            $hasil[] = $relatif;
        }
    }

    return $hasil;
}

/** @return list<string> berkas di bawah app/ yang isinya cocok dengan pola */
function berkasYangMemakai(string $polaBerkas, string $polaIsi): array
{
    $cocok = fn (string $relatif) => preg_match(
        $polaIsi,
        (string) file_get_contents(FOLDER_APP.'/'.$relatif),
    );

    return array_values(array_filter(berkasPhp($polaBerkas), $cocok));
}

/** @return class-string */
function namaKelas(string $relatif): string
{
    return 'App\\'.str_replace(['/', '.php'], ['\\', ''], $relatif);
}

describe('Dependency Rule (architecture.md)', function () {
    it('Domain tidak memakai Laravel, Eloquent, Carbon, atau Inertia', function () {
        $pelanggar = berkasYangMemakai(
            '#(^|/)Domain/.*\.php$#',
            '#\\\\?\b(Illuminate|Carbon|Inertia|Laravel)\\\\#',
        );

        expect($pelanggar)->toBe([]);
    });

    it('UseCases tidak memakai Infrastructure, Http, atau Laravel', function () {
        $pelanggar = berkasYangMemakai(
            '#(^|/)UseCases/.*\.php$#',
            '#\b(Illuminate\\\\|Features\\\\\w+\\\\(Infrastructure|Http)\\\\)#',
        );

        expect($pelanggar)->toBe([]);
    });
});

describe('Konvensi model (03-data-model.md)', function () {
    it('model Eloquent fitur ada di Infrastructure dan turunan ModelDasar', function () {
        $model = array_filter(
            array_map('namaKelas', berkasPhp('#^(Features|Bersama)/.*\.php$#')),
            fn (string $kelas) => is_subclass_of($kelas, Model::class)
                && $kelas !== ModelDasar::class,
        );
        $pelanggar = array_filter(
            $model,
            fn (string $kelas) => ! is_subclass_of($kelas, ModelDasar::class)
                || ! str_contains($kelas, '\\Infrastructure\\'),
        );

        expect(array_values($pelanggar))->toBe([]);
    });

    it('setiap model fitur menyetel $table secara eksplisit', function () {
        $model = array_filter(
            array_map('namaKelas', berkasPhp('#^Features/.*\.php$#')),
            fn (string $kelas) => is_subclass_of($kelas, ModelDasar::class),
        );
        $tabelDiwarisi = fn (string $kelas) => (new ReflectionProperty($kelas, 'table'))
            ->getDeclaringClass()->getName() !== $kelas;
        $tanpaTabel = array_filter($model, $tabelDiwarisi);

        expect(array_values($tanpaTabel))->toBe([]);
    });
});

it('env() hanya dibaca di config/ (laravel.md)', function () {
    expect(berkasYangMemakai('#\.php$#', '#(?<![\w>:$])env\(#'))->toBe([]);
});
