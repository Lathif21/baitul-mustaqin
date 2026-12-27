<script setup lang="ts">
// Mode scan Masuk/Keluar: dua tombol besar, juga F1 dan F2 dari mana saja di halaman scan, agar
// petugas tidak perlu meninggalkan scanner.
import { onBeforeUnmount, onMounted } from 'vue';

export type ModeScan = 'masuk' | 'keluar';

const props = defineProps<{ disabled?: boolean }>();
const emit = defineEmits<{ dipilih: [] }>();
const mode = defineModel<ModeScan>({ required: true });

const DAFTAR: { mode: ModeScan; label: string; tombol: string }[] = [
    { mode: 'masuk', label: 'Masuk', tombol: 'F1' },
    { mode: 'keluar', label: 'Keluar', tombol: 'F2' },
];

function pilih(baru: ModeScan): void {
    if (props.disabled) return;
    mode.value = baru;
    emit('dipilih');
}

function tombolFungsi(event: KeyboardEvent): void {
    const dipilih = DAFTAR.find((satu) => satu.tombol === event.key);
    if (!dipilih) return;
    event.preventDefault();
    pilih(dipilih.mode);
}

onMounted(() => window.addEventListener('keydown', tombolFungsi));
onBeforeUnmount(() => window.removeEventListener('keydown', tombolFungsi));
</script>

<template>
    <div class="flex gap-3" role="group" aria-label="Mode scan">
        <button
            v-for="satu in DAFTAR"
            :key="satu.mode"
            type="button"
            class="tombol flex-1 text-lg"
            :class="mode === satu.mode ? 'tombol-utama' : 'tombol-garis'"
            :aria-pressed="mode === satu.mode"
            :disabled="props.disabled"
            @click="pilih(satu.mode)"
        >
            {{ satu.label }} ({{ satu.tombol }})
        </button>
    </div>
</template>
