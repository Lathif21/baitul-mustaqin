// Komponen Vue dan format bersama untuk web dan aplikasi pos (UI-04).
// Komponen di sini hanya menerima props dan memancarkan event;
// tidak boleh mengimpor Inertia atau API Tauri.
export { default as IsianPilihan } from './IsianPilihan.vue';
export { default as IsianTanggal } from './IsianTanggal.vue';
export { default as NotifikasiScan } from './NotifikasiScan.vue';
export type { Pilihan } from './pilihan';
export {
    bacaTanggal,
    formatHariTanggal,
    formatLama,
    formatTanggal,
    formatTanggalWaktu,
    formatWaktu,
    rapikanIsianTanggal,
    tanggalJamWib,
    type HasilBacaTanggal,
    type Lama,
} from './tanggal';
export {
    areaPotong,
    batasiPosisi,
    posisiAwal,
    ubahZoom,
    UKURAN_FOTO,
    ZOOM_MAKS,
    type Posisi,
    type Ruang,
    type Ukuran,
} from './bingkai-foto';
export { ukuranAlamat, type UkuranAlamat } from './ukuran-alamat';
export {
    tampilanNotifikasi,
    type NadaNotifikasi,
    type TampilanNotifikasi,
} from './notifikasi-scan';
