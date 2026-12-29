// Pencarian dan pengelompokan untuk dropdown dengan kotak cari (WIL-02). Hanya mengolah tampilan
// dari daftar yang diberikan; daftar itu sendiri tetap ditentukan server.

/** Satu pilihan dropdown. `kelompok` (misalnya provinsi) tampil sebagai judul di atas pilihannya. */
export type Pilihan = { kode: string; nama: string; kelompok?: string };

export type KelompokPilihan = { judul: string | null; pilihan: Pilihan[] };

function rapikan(teks: string): string {
    return teks.toLocaleLowerCase('id-ID');
}

/** Pilihan yang namanya (atau nama kelompoknya) memuat setiap kata pencarian. */
export function saringPilihan(daftar: Pilihan[], kata: string): Pilihan[] {
    const potongan = rapikan(kata).split(/\s+/).filter(Boolean);
    if (potongan.length === 0) return daftar;
    return daftar.filter((satu) => {
        const teks = rapikan(`${satu.nama} ${satu.kelompok ?? ''}`);
        return potongan.every((bagian) => teks.includes(bagian));
    });
}

/** Pilihan berurutan dengan kelompok yang sama dijadikan satu kelompok. */
export function kelompokkan(daftar: Pilihan[]): KelompokPilihan[] {
    const hasil: KelompokPilihan[] = [];
    for (const satu of daftar) {
        const judul = satu.kelompok ?? null;
        const terakhir = hasil.at(-1);
        if (terakhir !== undefined && terakhir.judul === judul) terakhir.pilihan.push(satu);
        else hasil.push({ judul, pilihan: [satu] });
    }
    return hasil;
}

/** Indeks pilihan aktif setelah panah atas (-1) atau bawah (1); -1 bila daftar kosong. */
export function geserAktif(indeks: number, arah: 1 | -1, jumlah: number): number {
    if (jumlah === 0) return -1;
    return Math.min(Math.max(indeks + arah, 0), jumlah - 1);
}
