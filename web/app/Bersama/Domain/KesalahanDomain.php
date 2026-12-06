<?php

namespace App\Bersama\Domain;

use DomainException;

/**
 * Aturan bisnis yang dilanggar (clean-code.md, bagian Errors). `kode()` stabil dan sama di PHP,
 * Rust, dan kunci pesan Vue; terjemahan ke pesan pengguna terjadi di lapisan masuk.
 */
abstract class KesalahanDomain extends DomainException
{
    abstract public function kode(): string;
}
