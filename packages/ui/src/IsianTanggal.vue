<script setup lang="ts">
import { ref, useId, useTemplateRef, watch } from 'vue';
import { bacaTanggal, formatTanggal, rapikanIsianTanggal } from './tanggal';

// Isian tanggal DD-MM-YYYY yang sama di semua peramban (UI-02). Nilai v-model berupa YYYY-MM-DD
// untuk server, atau string kosong bila isian kosong. Tanggal bisa diketik (tanda hubung disisipkan
// otomatis) atau dipilih dari kalender bawaan peramban lewat tombol kalender.
const props = defineProps<{ label: string }>();
const nilai = defineModel<string>({ required: true });

const id = useId();
const teks = ref(nilai.value === '' ? '' : formatTanggal(nilai.value));
const isSalah = ref(false);
const kalender = useTemplateRef<HTMLInputElement>('kalender');

watch(nilai, (baru) => {
    if (baru === '') teks.value = '';
    else if (bacaTanggal(teks.value).sah === false) teks.value = formatTanggal(baru);
});

/** Saat mengetik: isian dirapikan, nilai ikut berubah begitu sah, dan pesan salah hilang. */
function perbarui(): void {
    teks.value = rapikanIsianTanggal(teks.value);
    const hasil = bacaTanggal(teks.value);
    if (teks.value === '') nilai.value = '';
    else if (hasil.sah) nilai.value = hasil.iso;
    if (hasil.sah) isSalah.value = false;
}

/** Saat isian ditinggalkan: tandai isian yang belum sah. */
function periksa(): void {
    isSalah.value = teks.value !== '' && !bacaTanggal(teks.value).sah;
}

function bukaKalender(): void {
    kalender.value?.showPicker();
}

/** Tanggal dari kalender (YYYY-MM-DD) menjadi nilai dan teks isian. */
function pilihDariKalender(event: Event): void {
    const iso = (event.target as HTMLInputElement).value;
    nilai.value = iso;
    teks.value = iso === '' ? '' : formatTanggal(iso);
    isSalah.value = false;
}
</script>

<template>
    <div class="flex flex-col gap-1 font-semibold">
        <label :for="id">{{ props.label }}</label>
        <div class="relative">
            <input
                :id="id"
                v-model="teks"
                type="text"
                inputmode="numeric"
                maxlength="10"
                placeholder="DD-MM-YYYY"
                :aria-invalid="isSalah"
                :aria-describedby="isSalah ? `${id}-galat` : undefined"
                class="isian w-full pr-14"
                @input="perbarui"
                @blur="periksa"
            />
            <input
                ref="kalender"
                type="date"
                :value="nilai"
                tabindex="-1"
                aria-hidden="true"
                class="pointer-events-none absolute inset-0 opacity-0"
                @change="pilihDariKalender"
            />
            <button
                type="button"
                aria-label="Buka kalender"
                class="absolute inset-y-0 right-0 flex w-12 cursor-pointer items-center justify-center rounded-r-xl text-teks"
                @click="bukaKalender"
            >
                <svg
                    xmlns="http://www.w3.org/2000/svg"
                    viewBox="0 0 24 24"
                    width="22"
                    height="22"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    aria-hidden="true"
                >
                    <rect x="3" y="4" width="18" height="18" rx="2" />
                    <path d="M16 2v4M8 2v4M3 10h18" />
                </svg>
            </button>
        </div>
        <span v-if="isSalah" :id="`${id}-galat`" class="font-medium text-bahaya">
            Tanggal harus DD-MM-YYYY, misalnya 06-12-2026.
        </span>
    </div>
</template>
