<script setup lang="ts">
// Kerangka tampilan pos: navigasi halaman Scan dan Cari santri, serta status database lokal.
// Login (AUTH-06) dan sinkron menyusul membungkus kerangka ini.
import { onMounted, ref } from 'vue';
import HalamanCari from './components/HalamanCari.vue';
import HalamanScan from './components/HalamanScan.vue';
import { notifikasiSantri, type Notifikasi } from './lib/hasil-scan';
import {
    pesanDari,
    statusAplikasi,
    type RingkasanSantri,
    type StatusAplikasi,
} from './lib/perintah';

type Halaman = 'scan' | 'cari';

const halaman = ref<Halaman>('scan');
const dariPencarian = ref<Notifikasi | undefined>();
const status = ref<StatusAplikasi | null>(null);
const galat = ref('');

function pilihSantri(santri: RingkasanSantri): void {
    dariPencarian.value = notifikasiSantri(santri);
    halaman.value = 'scan';
}

function buka(tujuan: Halaman): void {
    dariPencarian.value = undefined;
    halaman.value = tujuan;
}

onMounted(async () => {
    try {
        status.value = await statusAplikasi();
    } catch (kesalahan) {
        galat.value = pesanDari(kesalahan, 'Aplikasi pos gagal disiapkan.');
    }
});
</script>

<template>
    <div class="mx-auto flex min-h-screen max-w-4xl flex-col gap-6 p-8">
        <header class="flex flex-wrap items-center gap-4">
            <h1 class="flex-1 text-2xl font-semibold">Pos Baitul Mustaqin</h1>
            <nav class="flex gap-2" aria-label="Halaman">
                <button
                    v-for="[tujuan, label] in [
                        ['scan', 'Scan'],
                        ['cari', 'Cari santri'],
                    ] as const"
                    :key="tujuan"
                    type="button"
                    class="tombol"
                    :class="halaman === tujuan ? 'tombol-utama' : 'tombol-garis'"
                    :aria-current="halaman === tujuan ? 'page' : undefined"
                    @click="buka(tujuan)"
                >
                    {{ label }}
                </button>
            </nav>
        </header>
        <p v-if="galat" class="pesan-galat" role="alert">{{ galat }}</p>
        <main class="flex-1">
            <HalamanScan
                v-if="halaman === 'scan'"
                :key="dariPencarian?.judul ?? 'scan'"
                :notifikasi-awal="dariPencarian"
            />
            <HalamanCari v-else @pilih="pilihSantri" />
        </main>
        <footer v-if="status" class="teks-redup text-sm">
            Versi {{ status.versi }} · database lokal versi {{ status.versi_skema }}
        </footer>
    </div>
</template>
