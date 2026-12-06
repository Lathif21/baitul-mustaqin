import type { Terpilih } from './PilihWilayah.vue';

// Formulir santri yang sudah ada mengirim wilayah terpilih lewat header, bukan query string,
// agar URL berisi ID santri tidak membawa bagian alamatnya (PRIV-01, D-62).
export function headerPilihanWilayah(terpilih: Terpilih): Record<string, string> {
    const kode = [terpilih.provinsi, terpilih.kabkota, terpilih.kecamatan];
    return { 'X-Pilihan-Wilayah': kode.map((satu) => satu ?? '').join(',') };
}
