<script setup lang="ts">
// Halaman scan (UI-01, UI-03): mode Masuk/Keluar dipilih dengan tombol atau F1/F2, fokus selalu di
// isian scan, Enter mengakhiri scan, dan isian diabaikan selama hasil sebelumnya diproses. Kartu
// santri di mode Masuk langsung diperiksa aturan scan masuk (KED-01); di mode Keluar membuka scan
// keluar (KED-02), dan scan berikutnya menjadi bukti pengambilan barang (TTP-03).
import { nextTick, onMounted, ref, useTemplateRef } from 'vue';
import { NotifikasiScan } from '@baitul-mustaqin/ui';
import FormScanKeluar from './FormScanKeluar.vue';
import FormScanMasuk from './FormScanMasuk.vue';
import PilihMode, { type ModeScan } from './PilihMode.vue';
import { notifikasiSantri, notifikasiScan, type Notifikasi } from '../lib/hasil-scan';
import {
    periksaScanKeluar,
    periksaScanMasuk,
    pesanDari,
    pindai,
    type HasilCatatMasuk,
    type HasilScan,
    type PilihanKeluar,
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
const keluar = ref<{ santri: RingkasanSantri; pilihan: PilihanKeluar } | null>(null);
const formKeluar = useTemplateRef<InstanceType<typeof FormScanKeluar>>('formKeluar');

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
        await tangani(await pindai(dipindai));
    } catch (galat) {
        tampilkan({ nada: 'ditolak', judul: pesanDari(galat, 'Scan gagal diproses.') });
    } finally {
        sibuk.value = false;
        fokuskan();
    }
}

async function tangani(hasil: HasilScan): Promise<void> {
    if (formKeluar.value) tampilkan(await formKeluar.value.terimaScan(hasil));
    else if (hasil.jenis === 'kartu_santri') await kartuSantri(hasil.santri);
    else if (hasil.jenis === 'tanda_terima' && mode.value === 'keluar') {
        tampilkan({
            nada: 'info',
            judul: 'Scan kartu santri dulu',
            pesan: 'Lalu tanda terimanya.',
        });
    } else tampilkan(notifikasiScan(hasil));
}

async function kartuSantri(santri: RingkasanSantri): Promise<void> {
    if (mode.value === 'keluar') return bukaKeluar(santri);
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

async function bukaKeluar(santri: RingkasanSantri): Promise<void> {
    try {
        keluar.value = { santri, pilihan: await periksaScanKeluar(santri.id) };
        tampilkan(notifikasiSantri(santri));
    } catch (galat) {
        tampilkan({ nada: 'ditolak', judul: santri.nama, pesan: pesanDari(galat, 'Ditolak.') });
    }
}

function selesaiKeluar(): void {
    const nama = keluar.value?.santri.nama ?? '';
    keluar.value = null;
    tampilkan({ nada: 'berhasil', judul: `Scan keluar tercatat: ${nama}` });
    fokuskan();
}

function batal(): void {
    masuk.value = null;
    keluar.value = null;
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
        <PilihMode
            v-model="mode"
            :disabled="masuk !== null || keluar !== null"
            @dipilih="fokuskan"
        />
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
            @batal="batal"
        />
        <FormScanKeluar
            v-if="keluar"
            ref="formKeluar"
            :key="keluar.santri.id"
            :santri="keluar.santri"
            :pilihan="keluar.pilihan"
            @selesai="selesaiKeluar"
            @batal="batal"
        />
    </section>
</template>
