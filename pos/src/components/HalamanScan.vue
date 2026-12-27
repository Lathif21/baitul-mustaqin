<script setup lang="ts">
// Halaman scan (UI-01, UI-03): fokus selalu di isian scan, Enter mengakhiri scan, dan isian
// diabaikan selama hasil sebelumnya masih diproses. Hasil tampil dengan warna, teks, dan bunyi.
import { nextTick, onMounted, ref, useTemplateRef } from 'vue';
import { NotifikasiScan } from '@baitul-mustaqin/ui';
import { notifikasiScan, type Notifikasi } from '../lib/hasil-scan';
import { pesanDari, pindai } from '../lib/perintah';
import { bunyikan } from '../lib/suara';

const props = defineProps<{ notifikasiAwal?: Notifikasi }>();

const isian = useTemplateRef<HTMLInputElement>('isian');
const isi = ref('');
const sibuk = ref(false);
const notifikasi = ref<Notifikasi | null>(props.notifikasiAwal ?? null);

function fokuskan(): void {
    void nextTick(() => isian.value?.focus());
}

async function proses(): Promise<void> {
    const dipindai = isi.value;
    isi.value = '';
    if (sibuk.value || dipindai.trim() === '') return;
    sibuk.value = true;
    try {
        tampilkan(notifikasiScan(await pindai(dipindai)));
    } catch (galat) {
        tampilkan({ nada: 'ditolak', judul: pesanDari(galat, 'Scan gagal diproses.') });
    } finally {
        sibuk.value = false;
        fokuskan();
    }
}

/** Fokus kembali ke isian scan bila hilang ke luar, tetapi Tab ke tombol lain tetap bisa. */
function jagaFokus(event: FocusEvent): void {
    if (event.relatedTarget === null) fokuskan();
}

function tampilkan(baru: Notifikasi): void {
    notifikasi.value = baru;
    bunyikan(baru.nada);
}

onMounted(fokuskan);
</script>

<template>
    <section class="flex flex-col gap-6" aria-labelledby="judul-scan">
        <h2 id="judul-scan" class="judul-halaman">Scan</h2>
        <div class="flex flex-col gap-1 font-semibold">
            <label for="isian-scan">Scan kartu santri atau tanda terima</label>
            <input
                id="isian-scan"
                ref="isian"
                v-model="isi"
                class="isian text-lg"
                autocomplete="off"
                :aria-busy="sibuk"
                :readonly="sibuk"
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
    </section>
</template>
