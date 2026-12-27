<script setup lang="ts">
// Notifikasi hasil scan yang sama di pos dan web (UI-03, UI-04). Aksi lanjutan (bila ada) diisi
// lewat slot oleh halaman pemakai.
import { computed } from 'vue';
import { tampilanNotifikasi, type NadaNotifikasi } from './notifikasi-scan';

const props = defineProps<{ nada: NadaNotifikasi; judul: string; pesan?: string }>();

const tampilan = computed(() => tampilanNotifikasi(props.nada));
</script>

<template>
    <section :class="tampilan.kelas" :role="tampilan.peran" class="flex flex-col gap-1">
        <p class="text-sm font-bold uppercase tracking-wide">{{ tampilan.label }}</p>
        <p class="text-xl font-semibold">{{ props.judul }}</p>
        <p v-if="props.pesan">{{ props.pesan }}</p>
        <div v-if="$slots.default" class="mt-2 flex flex-wrap gap-2">
            <slot />
        </div>
    </section>
</template>
