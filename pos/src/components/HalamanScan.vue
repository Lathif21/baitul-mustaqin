<script setup lang="ts">
// Halaman scan (UI-01, UI-03): mode Masuk/Keluar dipilih dengan tombol atau F1/F2, fokus selalu di
// isian scan, Enter mengakhiri scan, dan isian diabaikan selama hasil sebelumnya diproses. Kartu
// santri di mode Masuk langsung diperiksa aturan scan masuk (KED-01).
import { nextTick, onMounted, ref, useTemplateRef } from 'vue';
import { NotifikasiScan } from '@baitul-mustaqin/ui';
import FormScanMasuk from './FormScanMasuk.vue';
import PilihMode, { type ModeScan } from './PilihMode.vue';
import { notifikasiSantri, notifikasiScan, type Notifikasi } from '../lib/hasil-scan';
import {
    periksaScanMasuk,
    pesanDari,
    pindai,
    type HasilCatatMasuk,
    type PilihanMasuk,
    type RingkasanSantri,
} from '../lib/perintah';
import { bunyikan } from '../lib/suara';

const props = defineProps<{ santriAwal?: RingkasanSantri }>();

const isian = useTemplateRef<HTMLInputElement>('isian');
const isi = ref('');
const mode = ref<ModeScan>('masuk');
const sibuk = ref(false);
const notifikasi = ref<Notifikasi | null>(null);
const masuk = ref<{ santri: RingkasanSantri; pilihan: PilihanMasuk } | null>(null);

function fokuskan(): void {
    void nextTick(() => isian.value?.focus());
}

/** Fokus kembali ke isian scan bila hilang ke luar, tetapi Tab ke tombol lain tetap bisa. */
function jagaFokus(event: FocusEvent): void {
    if (event.relatedTarget === null && masuk.value === null) fokuskan();
}

function tampilkan(baru: Notifikasi): void {
    notifikasi.value = baru;
    bunyikan(baru.nada);
}

async function proses(): Promise<void> {
    const dipindai = isi.value;
    isi.value = '';
    if (sibuk.value || dipindai.trim() === '') return;
    sibuk.value = true;
    try {
        const hasil = await pindai(dipindai);
        if (hasil.jenis === 'kartu_santri') await kartuSantri(hasil.santri);
        else tampilkan(notifikasiScan(hasil));
    } catch (galat) {
        tampilkan({ nada: 'ditolak', judul: pesanDari(galat, 'Scan gagal diproses.') });
    } finally {
        sibuk.value = false;
        fokuskan();
    }
}

async function kartuSantri(santri: RingkasanSantri): Promise<void> {
    if (mode.value === 'keluar') {
        tampilkan({ nada: 'info', judul: santri.nama, pesan: 'Scan keluar belum tersedia.' });
        return;
    }
    try {
        masuk.value = { santri, pilihan: await periksaScanMasuk(santri.id) };
        tampilkan(notifikasiSantri(santri));
    } catch (galat) {
        tampilkan({ nada: 'ditolak', judul: santri.nama, pesan: pesanDari(galat, 'Ditolak.') });
    }
}

function selesaiMasuk(hasil: HasilCatatMasuk): void {
    const nama = masuk.value?.santri.nama ?? '';
    masuk.value = null;
    const titipan = hasil.kode_tanda_terima ? `Tanda terima ${hasil.kode_tanda_terima}` : '';
    tampilkan({ nada: 'berhasil', judul: `Scan masuk tercatat: ${nama}`, pesan: titipan });
    fokuskan();
}

function batalMasuk(): void {
    masuk.value = null;
    notifikasi.value = null;
    fokuskan();
}

onMounted(async () => {
    fokuskan();
    if (props.santriAwal) await kartuSantri(props.santriAwal);
});
</script>

<template>
    <section class="flex flex-col gap-6" aria-labelledby="judul-scan">
        <h2 id="judul-scan" class="judul-halaman">Scan</h2>
        <PilihMode v-model="mode" :disabled="masuk !== null" @dipilih="fokuskan" />
        <div class="flex flex-col gap-1 font-semibold">
            <label for="isian-scan">Scan kartu santri atau tanda terima</label>
            <input
                id="isian-scan"
                ref="isian"
                v-model="isi"
                class="isian text-lg"
                autocomplete="off"
                :aria-busy="sibuk"
                :readonly="sibuk || masuk !== null"
                @keydown.enter.prevent="proses"
                @blur="jagaFokus"
            />
        </div>
        <NotifikasiScan
            v-if="notifikasi"
            :nada="notifikasi.nada"
            :judul="notifikasi.judul"
            :pesan="notifikasi.pesan"
        />
        <FormScanMasuk
            v-if="masuk"
            :key="masuk.santri.id"
            :santri="masuk.santri"
            :pilihan="masuk.pilihan"
            @selesai="selesaiMasuk"
            @batal="batalMasuk"
        />
    </section>
</template>
