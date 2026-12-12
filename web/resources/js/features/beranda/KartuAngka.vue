<script setup lang="ts">
import type { LucideIcon } from 'lucide-vue-next';
import { formatAngka } from './ringkasan';

// Satu angka ringkasan beranda dengan judul, ikon, dan keterangan; slot untuk tautan lanjutan.
defineProps<{ judul: string; nilai: number; keterangan: string; ikon: LucideIcon }>();
</script>

<template>
    <section class="kartu flex flex-col gap-3">
        <div class="flex items-center justify-between gap-3">
            <h2 class="font-bold text-redup">{{ judul }}</h2>
            <span
                class="flex size-11 shrink-0 items-center justify-center rounded-xl bg-utama-muda text-utama"
            >
                <component :is="ikon" :size="22" aria-hidden="true" />
            </span>
        </div>
        <p class="text-4xl font-extrabold text-utama-gelap">{{ formatAngka(nilai) }}</p>
        <p class="teks-redup text-base">{{ keterangan }}</p>
        <slot />
    </section>
</template>
