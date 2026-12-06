// Domisili sebagai satu baris teks: alamat, RT/RW, desa, kecamatan, kab/kota (SAN-03, SAN-04).
export type Domisili = {
    desa: string | null;
    kecamatan: string | null;
    kabkota: string;
    alamat: string | null;
    rt: string | null;
    rw: string | null;
};

export function teksDomisili(d: Domisili): string {
    const rtRw = d.rt || d.rw ? `RT ${d.rt ?? '-'}/RW ${d.rw ?? '-'}` : null;
    return [d.alamat, rtRw, d.desa, d.kecamatan, d.kabkota].filter(Boolean).join(', ');
}
