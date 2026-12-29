<script setup lang="ts">
// Peringatan BitLocker (PRIV-06, D-99): diperiksa sekali saat aplikasi dibuka. Pos tetap bisa
// dipakai; spanduk hanya muncul bila drive folder data pasti tidak terenkripsi.
import { onMounted, ref } from 'vue';
import { statusBitLocker } from '../lib/perintah';

const tidakAktif = ref(false);

onMounted(async () => {
    try {
        tidakAktif.value = (await statusBitLocker()) === 'tidak_aktif';
    } catch {
        // Status yang tidak terbaca tidak boleh mengganggu layar scan.
    }
});
</script>

<template>
    <p v-if="tidakAktif" class="kotak-peringatan font-semibold" role="status">
        BitLocker belum aktif: data santri di komputer ini tidak terenkripsi. Minta pengurus
        mengaktifkan BitLocker di drive ini.
    </p>
</template>
