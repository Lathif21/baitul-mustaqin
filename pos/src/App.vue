<script setup lang="ts">
// Kerangka tampilan pos: pasang perangkat (D-93), login Admin (AUTH-06), lalu halaman Scan,
// Cari santri, dan Perlu ditinjau dengan indikator sinkron yang selalu terlihat (OFF-03).
import { onMounted, onUnmounted, ref } from 'vue';
import HalamanCari from './components/HalamanCari.vue';
import HalamanScan from './components/HalamanScan.vue';
import HalamanTinjauan from './components/HalamanTinjauan.vue';
import IndikatorSinkron from './components/IndikatorSinkron.vue';
import LayarMasuk from './components/LayarMasuk.vue';
import LayarPasang from './components/LayarPasang.vue';
import SpandukBitLocker from './components/SpandukBitLocker.vue';
import SpandukPembaruan from './components/SpandukPembaruan.vue';
import {
    keluar,
    pesanDari,
    sesiSaatIni,
    statusAplikasi,
    statusSinkron,
    type InfoSesi,
    type RingkasanSantri,
    type StatusAplikasi,
    type StatusSinkron,
} from './lib/perintah';

type Halaman = 'scan' | 'cari' | 'tinjau';

const JEDA_STATUS_MS = 10_000;

const halaman = ref<Halaman>('scan');
const dariPencarian = ref<RingkasanSantri | undefined>();
const status = ref<StatusAplikasi | null>(null);
const sinkron = ref<StatusSinkron | null>(null);
const sesi = ref<InfoSesi | null>(null);
const galat = ref('');
let pengulang: ReturnType<typeof setInterval> | undefined;

function pilihSantri(santri: RingkasanSantri): void {
    dariPencarian.value = santri;
    halaman.value = 'scan';
}

function buka(tujuan: Halaman): void {
    dariPencarian.value = undefined;
    halaman.value = tujuan;
}

/** Status sinkron dan sesi dibaca ulang berkala; sesi yang berakhir kembali ke layar login. */
async function segarkan(): Promise<void> {
    try {
        sinkron.value = await statusSinkron();
        sesi.value = await sesiSaatIni();
    } catch (kesalahan) {
        galat.value = pesanDari(kesalahan, 'Status sinkron gagal dibaca.');
    }
}

async function keluarSesi(): Promise<void> {
    await keluar();
    sesi.value = null;
}

onMounted(async () => {
    try {
        status.value = await statusAplikasi();
    } catch (kesalahan) {
        galat.value = pesanDari(kesalahan, 'Aplikasi pos gagal disiapkan.');
    }
    await segarkan();
    pengulang = setInterval(segarkan, JEDA_STATUS_MS);
});

onUnmounted(() => clearInterval(pengulang));
</script>

<template>
    <div class="mx-auto flex min-h-screen max-w-4xl flex-col gap-6 p-8">
        <header class="flex flex-wrap items-center gap-4">
            <h1 class="flex-1 text-2xl font-semibold">Pos Baitul Mustaqin</h1>
            <nav v-if="sesi" class="flex flex-wrap gap-2" aria-label="Halaman">
                <button
                    v-for="[tujuan, label] in [
                        ['scan', 'Scan'],
                        ['cari', 'Cari santri'],
                        ['tinjau', `Perlu ditinjau (${sinkron?.jumlah_perlu_ditinjau ?? 0})`],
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
                <button type="button" class="tombol tombol-garis" @click="keluarSesi">
                    Keluar
                </button>
            </nav>
        </header>
        <SpandukBitLocker />
        <p v-if="galat" class="pesan-galat" role="alert">{{ galat }}</p>
        <IndikatorSinkron v-if="sinkron?.nama_perangkat" :status="sinkron" @berubah="segarkan" />
        <SpandukPembaruan v-if="sinkron?.nama_perangkat" />
        <main class="flex-1">
            <template v-if="sinkron && !sinkron.nama_perangkat">
                <LayarPasang @terpasang="segarkan" />
            </template>
            <template v-else-if="sinkron && !sesi">
                <LayarMasuk @masuk="(baru) => (sesi = baru)" />
            </template>
            <template v-else-if="sesi">
                <p class="teks-redup mb-4 text-sm">
                    Masuk sebagai {{ sesi.nama_tampilan }}
                    <span v-if="sesi.is_offline"> (login offline)</span>
                </p>
                <HalamanScan
                    v-if="halaman === 'scan'"
                    :key="dariPencarian?.id ?? 'scan'"
                    :santri-awal="dariPencarian"
                />
                <HalamanCari v-else-if="halaman === 'cari'" @pilih="pilihSantri" />
                <HalamanTinjauan v-else @berubah="segarkan" />
            </template>
        </main>
        <footer v-if="status" class="teks-redup text-sm">
            Versi {{ status.versi }} · database lokal versi {{ status.versi_skema }}
        </footer>
    </div>
</template>
