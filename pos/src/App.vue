<script setup lang="ts">
// Kerangka aplikasi pos (Langkah 6): memastikan inti Rust dan database lokal siap. Halaman login,
// scan, dan sinkron menyusul di tugas berikutnya.
import { onMounted, ref } from 'vue';
import { isPesanGalat, statusAplikasi, type StatusAplikasi } from './lib/perintah';

const status = ref<StatusAplikasi | null>(null);
const galat = ref('');

onMounted(async () => {
    try {
        status.value = await statusAplikasi();
    } catch (kesalahan) {
        galat.value = isPesanGalat(kesalahan) ? kesalahan.pesan : 'Aplikasi pos gagal disiapkan.';
    }
});
</script>

<template>
    <main class="mx-auto max-w-3xl p-8">
        <h1 class="text-2xl font-semibold">Pos Baitul Mustaqin</h1>
        <p v-if="galat" class="pesan-galat" role="alert">{{ galat }}</p>
        <p v-else-if="status" role="status">
            Siap · versi {{ status.versi }} · database lokal versi {{ status.versi_skema }}
        </p>
        <p v-else role="status">Menyiapkan aplikasi…</p>
    </main>
</template>
