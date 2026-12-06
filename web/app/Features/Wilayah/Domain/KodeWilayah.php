<?php

namespace App\Features\Wilayah\Domain;

/** Kode wilayah Kemendagri tanpa titik: 2, 4, 6, atau 10 digit (03-data-model.md). */
final readonly class KodeWilayah
{
    private function __construct(private string $nilai) {}

    /** Menerima kode dengan atau tanpa titik, misalnya `35.17.01.2001` atau `3517012001`. */
    public static function dari(string $kode): self
    {
        $tanpaTitik = str_replace('.', '', trim($kode));
        if (! preg_match('/^\d{2}(\d{2}(\d{2}(\d{4})?)?)?$/', $tanpaTitik)) {
            throw new KodeWilayahTidakValid;
        }

        return new self($tanpaTitik);
    }

    public function nilai(): string
    {
        return $this->nilai;
    }

    public function tingkat(): Tingkat
    {
        return match (strlen($this->nilai)) {
            2 => Tingkat::Provinsi,
            4 => Tingkat::Kabkota,
            6 => Tingkat::Kecamatan,
            default => Tingkat::Desa,
        };
    }

    /** Kode satu tingkat di atasnya; provinsi tidak punya induk. */
    public function induk(): ?self
    {
        return match ($this->tingkat()) {
            Tingkat::Provinsi => null,
            Tingkat::Kabkota => new self(substr($this->nilai, 0, 2)),
            Tingkat::Kecamatan => new self(substr($this->nilai, 0, 4)),
            Tingkat::Desa => new self(substr($this->nilai, 0, 6)),
        };
    }

    public function sama(self $lain): bool
    {
        return $this->nilai === $lain->nilai;
    }
}
