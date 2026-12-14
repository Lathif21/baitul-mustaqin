// Label kode aksi log aktivitas (LOG-04), dipakai halaman log dan beranda (D-68). Kode yang belum
// punya label ditampilkan apa adanya.
const LABEL_AKSI: Record<string, string> = {
    login_berhasil: 'Login berhasil',
    login_gagal: 'Login gagal',
    akun_dibuat: 'Akun dibuat',
    akun_dinonaktifkan: 'Akun dinonaktifkan',
    akun_diaktifkan: 'Akun diaktifkan',
    password_direset: 'Password direset',
    santri_dibuat: 'Santri didaftarkan',
    domisili_dipindah: 'Domisili dipindah',
    alamat_dikoreksi: 'Alamat dikoreksi',
    kedatangan_sebelumnya_diubah: 'Kedatangan sebelumnya diubah',
    impor_dimulai: 'Impor data lama dimulai',
    impor_disimpan: 'Impor data lama disimpan ke data santri',
    santri_digabung: 'Santri duplikat digabung',
    izin_diterbitkan: 'Izin diterbitkan',
    izin_dibatalkan: 'Izin dibatalkan',
    calon_duplikat_ditolak: 'Calon duplikat dinyatakan bukan duplikat',
    nik_dilengkapi: 'NIK santri dilengkapi',
    perangkat_didaftarkan: 'Perangkat pos didaftarkan',
    token_perangkat_dicabut: 'Token perangkat pos dicabut',
    token_perangkat_dibuat: 'Token perangkat pos dibuat ulang',
    kamar_dibuat: 'Kamar ditambahkan',
    kamar_diubah: 'Kamar diubah',
    kamar_dinonaktifkan: 'Kamar dinonaktifkan',
    kamar_diaktifkan: 'Kamar diaktifkan',
    loker_ditambah: 'Loker ditambahkan',
    jenis_barang_dibuat: 'Jenis barang ditambahkan',
    jenis_barang_diubah: 'Nama jenis barang diubah',
    jenis_barang_digabung: 'Jenis barang dari pos digabung',
    scan_masuk: 'Scan masuk',
    barang_dititipkan: 'Barang dititipkan',
    scan_keluar: 'Scan keluar',
    barang_diambil: 'Barang titipan diambil',
    aksi_pos_ditinjau: 'Aksi pos ditolak ditinjau',
    kedatangan_dikoreksi: 'Kedatangan dikoreksi',
    kejadian_penitipan_dicatat: 'Kejadian penitipan dicatat',
};

export function labelAksi(kode: string): string {
    return LABEL_AKSI[kode] ?? kode;
}
