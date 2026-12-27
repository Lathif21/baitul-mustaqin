-- Santri yang disentuh aksi, hanya di perangkat dan tidak ikut dikirim. Bila server menolak aksi,
-- sinkron menarik ulang santri ini (D-79). Aksi scan_keluar hanya membawa kedatangan_id, dan
-- kedatangan aktifnya sudah dihapus dari salinan lokal saat keluar.
ALTER TABLE antrean_aksi ADD COLUMN santri_id TEXT;
