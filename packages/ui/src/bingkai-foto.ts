// Hitungan crop foto santri ke bingkai 3:4 (FOTO-02). Gambar digeser dan diperbesar di belakang
// bingkai tetap; area di dalam bingkai menjadi foto. Semua ukuran dalam piksel.

export type Ukuran = { lebar: number; tinggi: number };

/** Letak sudut kiri atas gambar terhadap bingkai (≤ 0), dan perbesaran (1 = menutup bingkai). */
export type Posisi = { x: number; y: number; zoom: number };

export type Area = { x: number; y: number; lebar: number; tinggi: number };

/** Ukuran gambar asli dan ukuran bingkai di layar. */
export type Ruang = { gambar: Ukuran; bingkai: Ukuran };

/** Ukuran foto hasil crop: 3:4, setinggi 800 px (batas server). */
export const UKURAN_FOTO: Ukuran = { lebar: 600, tinggi: 800 };

export const ZOOM_MAKS = 3;

function skala({ gambar, bingkai }: Ruang, zoom: number): number {
    return Math.max(bingkai.lebar / gambar.lebar, bingkai.tinggi / gambar.tinggi) * zoom;
}

function jepit(nilai: number, bawah: number, atas: number): number {
    return Math.min(atas, Math.max(bawah, nilai));
}

/** Gambar selalu menutup seluruh bingkai: tidak ada tepi kosong di foto. */
export function batasiPosisi(posisi: Posisi, ruang: Ruang): Posisi {
    const { gambar, bingkai } = ruang;
    const zoom = jepit(posisi.zoom, 1, ZOOM_MAKS);
    const s = skala(ruang, zoom);
    return {
        x: jepit(posisi.x, bingkai.lebar - gambar.lebar * s, 0),
        y: jepit(posisi.y, bingkai.tinggi - gambar.tinggi * s, 0),
        zoom,
    };
}

/** Awal crop: gambar di tengah bingkai tanpa perbesaran. */
export function posisiAwal(ruang: Ruang): Posisi {
    const { gambar, bingkai } = ruang;
    const s = skala(ruang, 1);
    const x = (bingkai.lebar - gambar.lebar * s) / 2;
    const y = (bingkai.tinggi - gambar.tinggi * s) / 2;
    return { x, y, zoom: 1 };
}

/** Perbesaran baru dengan titik tengah bingkai tetap di bagian gambar yang sama. */
export function ubahZoom(posisi: Posisi, zoom: number, ruang: Ruang): Posisi {
    const { bingkai } = ruang;
    const lama = skala(ruang, posisi.zoom);
    const baru = skala(ruang, jepit(zoom, 1, ZOOM_MAKS));
    const tengahX = (bingkai.lebar / 2 - posisi.x) / lama;
    const tengahY = (bingkai.tinggi / 2 - posisi.y) / lama;
    const x = bingkai.lebar / 2 - tengahX * baru;
    const y = bingkai.tinggi / 2 - tengahY * baru;
    return batasiPosisi({ x, y, zoom }, ruang);
}

/** Bagian gambar asli (piksel gambar) yang terlihat di dalam bingkai. */
export function areaPotong(posisi: Posisi, ruang: Ruang): Area {
    const { bingkai } = ruang;
    const s = skala(ruang, posisi.zoom);
    return {
        x: -posisi.x / s,
        y: -posisi.y / s,
        lebar: bingkai.lebar / s,
        tinggi: bingkai.tinggi / s,
    };
}
