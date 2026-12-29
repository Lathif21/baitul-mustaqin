-- Pemasangan perangkat dan login aplikasi pos (D-93). Token perangkat tidak disimpan di sini,
-- melainkan di Windows Credential Manager.

-- Satu baris: alamat server dan perangkat yang terpasang, serta waktu sinkron terakhir (OFF-03).
CREATE TABLE pengaturan_perangkat (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    alamat_server TEXT NOT NULL CHECK (alamat_server <> ''),
    perangkat_id TEXT NOT NULL CHECK (perangkat_id <> ''),
    nama_perangkat TEXT NOT NULL CHECK (nama_perangkat <> ''),
    sinkron_terakhir_at TEXT
) STRICT;

-- Login offline (OP-13): nama untuk layar, dan kunci 15 menit setelah 5 kali gagal.
ALTER TABLE sesi_lokal ADD COLUMN nama_tampilan TEXT NOT NULL DEFAULT '';
ALTER TABLE sesi_lokal ADD COLUMN gagal INTEGER NOT NULL DEFAULT 0 CHECK (gagal >= 0);
ALTER TABLE sesi_lokal ADD COLUMN terkunci_sampai TEXT;
