-- Salinan lokal dan antrean aplikasi pos (03-data-model.md, "Database lokal aplikasi pos").
-- Nama tabel dan kolom data yang ditarik sama dengan server/API tarik agar sinkron satu-satu.
-- Waktu disimpan sebagai teks RFC 3339 UTC, tanggal sebagai `YYYY-MM-DD`.

CREATE TABLE santri_ringkas (
    id TEXT PRIMARY KEY,
    nomor_santri TEXT UNIQUE CHECK (nomor_santri IS NULL OR length(nomor_santri) = 13),
    nama TEXT NOT NULL CHECK (nama <> ''),
    jenis_kelamin TEXT NOT NULL CHECK (jenis_kelamin IN ('L', 'P')),
    tanggal_lahir TEXT,
    status_nik TEXT NOT NULL
        CHECK (status_nik IN ('belum_diisi', 'valid_lokal', 'terverifikasi_dukcapil')),
    jumlah_kedatangan_sebelumnya INTEGER CHECK (jumlah_kedatangan_sebelumnya >= 0),
    jumlah_kedatangan_sistem INTEGER NOT NULL DEFAULT 0 CHECK (jumlah_kedatangan_sistem >= 0),
    keluar_terakhir_at TEXT
) STRICT;

-- Pencarian santri offline: nama dan tanggal lahir (SAN-03).
CREATE INDEX santri_ringkas_nama_tanggal_lahir ON santri_ringkas (lower(nama), tanggal_lahir);
CREATE INDEX santri_ringkas_tanggal_lahir ON santri_ringkas (tanggal_lahir);

-- Hanya santri dengan izin aktif atau kedatangan aktif (PRIV-06).
CREATE TABLE foto_santri (
    santri_id TEXT PRIMARY KEY REFERENCES santri_ringkas (id) ON DELETE CASCADE,
    file_path TEXT NOT NULL CHECK (file_path <> '')
) STRICT;

CREATE TABLE izin_aktif (
    id TEXT PRIMARY KEY,
    santri_id TEXT NOT NULL REFERENCES santri_ringkas (id) ON DELETE CASCADE,
    diterbitkan_at TEXT NOT NULL,
    kedaluwarsa_at TEXT NOT NULL CHECK (kedaluwarsa_at > diterbitkan_at)
) STRICT;

CREATE INDEX izin_aktif_santri ON izin_aktif (santri_id);

CREATE TABLE kamar (
    id TEXT PRIMARY KEY,
    nomor TEXT NOT NULL CHECK (nomor <> ''),
    jenis_kelamin TEXT NOT NULL CHECK (jenis_kelamin IN ('L', 'P')),
    aktif INTEGER NOT NULL DEFAULT 1 CHECK (aktif IN (0, 1))
) STRICT;

CREATE TABLE loker (
    id TEXT PRIMARY KEY,
    kode TEXT NOT NULL UNIQUE,
    jenis_kelamin TEXT NOT NULL CHECK (jenis_kelamin IN ('L', 'P'))
) STRICT;

CREATE TABLE jenis_barang (
    id TEXT PRIMARY KEY,
    nama TEXT NOT NULL CHECK (trim(nama) <> '')
) STRICT;

CREATE UNIQUE INDEX jenis_barang_nama ON jenis_barang (lower(trim(nama)));

-- Kedatangan yang belum keluar, termasuk yang dibuat lokal; satu per santri.
CREATE TABLE kedatangan_aktif (
    id TEXT PRIMARY KEY,
    santri_id TEXT NOT NULL UNIQUE REFERENCES santri_ringkas (id) ON DELETE CASCADE,
    izin_id TEXT NOT NULL UNIQUE,
    kamar_id TEXT NOT NULL REFERENCES kamar (id),
    waktu_masuk TEXT NOT NULL
) STRICT;

CREATE TABLE penitipan_aktif (
    id TEXT PRIMARY KEY,
    kedatangan_id TEXT NOT NULL UNIQUE REFERENCES kedatangan_aktif (id) ON DELETE CASCADE,
    loker_id TEXT NOT NULL REFERENCES loker (id),
    kode_tanda_terima TEXT NOT NULL UNIQUE,
    dititipkan_at TEXT NOT NULL
) STRICT;

-- Status loker: penitipan aktif per loker (TTP-05).
CREATE INDEX penitipan_aktif_loker ON penitipan_aktif (loker_id);

CREATE TABLE barang_titipan (
    id TEXT PRIMARY KEY,
    penitipan_id TEXT NOT NULL REFERENCES penitipan_aktif (id) ON DELETE CASCADE,
    jenis_barang_id TEXT NOT NULL REFERENCES jenis_barang (id),
    jumlah INTEGER NOT NULL CHECK (jumlah > 0),
    keterangan TEXT CHECK (keterangan IS NULL OR length(keterangan) <= 500)
) STRICT;

CREATE INDEX barang_titipan_penitipan ON barang_titipan (penitipan_id);

-- Aksi perangkat berurutan yang belum diterima server; `urutan` menjaga urutan kirim.
CREATE TABLE antrean_aksi (
    urutan INTEGER PRIMARY KEY AUTOINCREMENT,
    id TEXT NOT NULL UNIQUE,
    jenis TEXT NOT NULL CHECK (jenis <> ''),
    terjadi_at TEXT NOT NULL,
    pengguna_id TEXT NOT NULL,
    isi TEXT NOT NULL CHECK (json_valid(isi))
) STRICT;

-- Aksi yang ditolak server beserta kode alasannya (OFF-02).
CREATE TABLE perlu_ditinjau (
    id TEXT PRIMARY KEY,
    jenis TEXT NOT NULL,
    terjadi_at TEXT NOT NULL,
    isi TEXT NOT NULL CHECK (json_valid(isi)),
    kode TEXT NOT NULL CHECK (kode <> ''),
    ditolak_at TEXT NOT NULL
) STRICT;

-- Hash verifikasi login offline per akun dan batas berlakunya (OP-13).
CREATE TABLE sesi_lokal (
    pengguna_id TEXT PRIMARY KEY,
    username TEXT NOT NULL UNIQUE,
    hash_verifikasi TEXT NOT NULL,
    berlaku_sampai TEXT NOT NULL
) STRICT;

-- Cursor tarik terakhir per tabel API tarik (`<mikrodetik>_<uuid>`, D-78).
CREATE TABLE status_sinkron (
    tabel TEXT PRIMARY KEY CHECK (tabel IN ('santri', 'izin', 'kamar', 'loker', 'jenis_barang',
        'jenis_barang_alias', 'kedatangan', 'penitipan')),
    cursor TEXT NOT NULL
) STRICT;
