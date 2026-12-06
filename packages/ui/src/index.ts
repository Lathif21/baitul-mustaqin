// Komponen Vue dan format bersama untuk web dan aplikasi pos (UI-04).
// Komponen di sini hanya menerima props dan memancarkan event;
// tidak boleh mengimpor Inertia atau API Tauri.
export { default as IsianTanggal } from './IsianTanggal.vue';
export {
    bacaTanggal,
    formatTanggal,
    formatTanggalWaktu,
    formatWaktu,
    type HasilBacaTanggal,
} from './tanggal';
