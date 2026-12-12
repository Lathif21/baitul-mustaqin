<script setup lang="ts">
import { ref, useId, watch } from 'vue';
import { bacaTanggal, formatTanggal } from './tanggal';

// Isian tanggal DD-MM-YYYY yang sama di semua peramban (UI-02). Nilai v-model berupa YYYY-MM-DD
// untuk server, atau string kosong bila isian kosong.
const props = defineProps<{ label: string }>();
const nilai = defineModel<string>({ required: true });

const id = useId();
const teks = ref(nilai.value === '' ? '' : formatTanggal(nilai.value));
const isSalah = ref(false);

watch(nilai, (baru) => {
    if (baru === '') teks.value = '';
    else if (bacaTanggal(teks.value).sah === false) teks.value = formatTanggal(baru);
});

/** Saat mengetik: nilai ikut berubah begitu isian sah, dan pesan salah hilang. */
function perbarui(): void {
    const hasil = bacaTanggal(teks.value);
    if (teks.value.trim() === '') nilai.value = '';
    else if (hasil.sah) nilai.value = hasil.iso;
    if (hasil.sah) isSalah.value = false;
}

/** Saat isian ditinggalkan: tandai isian yang belum sah. */
function periksa(): void {
    isSalah.value = teks.value.trim() !== '' && !bacaTanggal(teks.value).sah;
}
</script>

<template>
    <div class="flex flex-col gap-1 font-semibold">
        <label :for="id">{{ props.label }}</label>
        <input
            :id="id"
            v-model="teks"
            type="text"
            inputmode="numeric"
            placeholder="DD-MM-YYYY"
            :aria-invalid="isSalah"
            :aria-describedby="isSalah ? `${id}-galat` : undefined"
            class="isian"
            @input="perbarui"
            @blur="periksa"
        />
        <span v-if="isSalah" :id="`${id}-galat`" class="font-medium text-bahaya">
            Tanggal harus DD-MM-YYYY, misalnya 06-12-2026.
        </span>
    </div>
</template>
