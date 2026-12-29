<script setup lang="ts">
// Spanduk pembaruan aplikasi pos (OP-15, D-98): diperiksa saat aplikasi dibuka dan tiap 6 jam,
// dipasang hanya saat Admin menekan tombol, jadi tidak pernah memotong scan.
import { onMounted, onUnmounted, ref } from 'vue';
import { pasangPembaruan, pesanDari, periksaPembaruan, type InfoPembaruan } from '../lib/perintah';

const JEDA_PERIKSA_MS = 6 * 60 * 60 * 1000;

const tersedia = ref<InfoPembaruan | null>(null);
const sibuk = ref(false);
const galat = ref('');
let pengulang: ReturnType<typeof setInterval> | undefined;

/** Pemeriksaan yang gagal tidak mengganggu layar; dicoba lagi pada putaran berikutnya. */
async function periksa(): Promise<void> {
    try {
        const hasil = await periksaPembaruan();
        tersedia.value = hasil.status === 'tersedia' ? hasil : tersedia.value;
    } catch {
        // Spanduk hanya muncul bila ada pembaruan; galat pemeriksaan tidak perlu dilihat Admin.
    }
}

async function pasang(): Promise<void> {
    if (sibuk.value) return;
    sibuk.value = true;
    galat.value = '';
    try {
        await pasangPembaruan();
    } catch (kesalahan) {
        galat.value = pesanDari(kesalahan, 'Pembaruan gagal. Coba lagi nanti.');
    } finally {
        sibuk.value = false;
    }
}

onMounted(() => {
    void periksa();
    pengulang = setInterval(periksa, JEDA_PERIKSA_MS);
});

onUnmounted(() => clearInterval(pengulang));
</script>

<template>
    <section v-if="tersedia" class="kotak-info flex flex-wrap items-center gap-4" role="status">
        <div class="flex-1">
            <p class="font-semibold">Pembaruan {{ tersedia.versi }} tersedia</p>
            <p v-if="tersedia.catatan" class="teks-redup">{{ tersedia.catatan }}</p>
            <p v-if="sibuk" class="teks-redup">
                Menyinkronkan lalu memasang. Aplikasi akan tertutup dan terbuka lagi.
            </p>
            <p v-if="galat" class="pesan-galat" role="alert">{{ galat }}</p>
        </div>
        <button type="button" class="tombol tombol-utama" :disabled="sibuk" @click="pasang">
            Pasang sekarang
        </button>
    </section>
</template>
