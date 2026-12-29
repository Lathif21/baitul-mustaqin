// Teks notifikasi untuk setiap hasil scan (UI-03). Keputusannya dibuat Rust; di sini hanya label.
import { formatTanggal, type NadaNotifikasi } from '@baitul-mustaqin/ui';
import type { HasilScan, RingkasanSantri } from './perintah';

export type Notifikasi = { nada: NadaNotifikasi; judul: string; pesan?: string };

const BELUM_TERSINKRON: Notifikasi = {
    nada: 'ditolak',
    judul: 'Data santri belum tersinkron',
    pesan: 'Santri ini belum ada di aplikasi pos. Sambungkan internet lalu sinkronkan.',
};

const TIDAK_DIKENAL: Notifikasi = {
    nada: 'ditolak',
    judul: 'QR tidak dikenal',
    pesan: 'Scan kartu santri atau tanda terima penitipan.',
};

export function keteranganSantri(santri: RingkasanSantri): string {
    const kelamin = santri.jenis_kelamin === 'L' ? 'Laki-laki' : 'Perempuan';
    const lahir = santri.tanggal_lahir ? `lahir ${formatTanggal(santri.tanggal_lahir)}` : '';
    return [santri.nomor_santri ?? 'Tanpa nomor', kelamin, lahir].filter(Boolean).join(' · ');
}

export function notifikasiSantri(santri: RingkasanSantri): Notifikasi {
    return { nada: 'berhasil', judul: santri.nama, pesan: keteranganSantri(santri) };
}

export function notifikasiScan(hasil: HasilScan): Notifikasi {
    switch (hasil.jenis) {
        case 'kartu_santri':
            return notifikasiSantri(hasil.santri);
        case 'data_belum_tersinkron':
            return BELUM_TERSINKRON;
        case 'tanda_terima':
            return { nada: 'info', judul: `Tanda terima TT-${hasil.kode}` };
        case 'tidak_dikenal':
            return TIDAK_DIKENAL;
    }
}
