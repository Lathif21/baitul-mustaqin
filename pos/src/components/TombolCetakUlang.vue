<script setup lang="ts">
// Cetak ulang tanda terima selama penitipan masih aktif (TTP-02). Rust membaca penitipannya dan
// mengirim struk ke printer; di sini hanya tombol dan hasilnya.
import { ref } from 'vue';
import { cetakTandaTerima, pesanDari } from '../lib/perintah';

const props = defineProps<{ santriId: string }>();

const status = ref('');
const isGagal = ref(false);
const sibuk = ref(false);

async function cetak(): Promise<void> {
    if (sibuk.value) return;
    sibuk.value = true;
    try {
        await cetakTandaTerima(props.santriId);
        status.value = 'Tanda terima dicetak.';
        isGagal.value = false;
    } catch (kesalahan) {
        status.value = pesanDari(kesalahan, 'Tanda terima gagal dicetak.');
        isGagal.value = true;
    } finally {
        sibuk.value = false;
    }
}
</script>

<template>
    <div class="flex flex-wrap items-center gap-3">
        <button type="button" class="tombol tombol-garis" :disabled="sibuk" @click="cetak">
            Cetak ulang tanda terima
        </button>
        <p v-if="isGagal" class="pesan-galat" role="alert">{{ status }}</p>
        <p v-else-if="status" class="teks-redup" role="status">{{ status }}</p>
    </div>
</template>
