// Tampilan notifikasi hasil scan (UI-03, UI-04): status tidak pernah hanya dibedakan warna, jadi
// setiap nada punya label teks; penolakan dibacakan pembaca layar sebagai alert.

export type NadaNotifikasi = 'berhasil' | 'ditolak' | 'info';

export type TampilanNotifikasi = {
    label: string;
    kelas: string;
    peran: 'alert' | 'status';
};

export function tampilanNotifikasi(nada: NadaNotifikasi): TampilanNotifikasi {
    switch (nada) {
        case 'berhasil':
            return { label: 'Berhasil', kelas: 'kotak-info', peran: 'status' };
        case 'ditolak':
            return { label: 'Ditolak', kelas: 'kotak-galat', peran: 'alert' };
        case 'info':
            return { label: 'Info', kelas: 'kotak-peringatan', peran: 'status' };
    }
}
