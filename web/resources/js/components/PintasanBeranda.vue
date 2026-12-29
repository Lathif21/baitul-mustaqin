<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { ChevronRight, type LucideIcon } from 'lucide-vue-next';

// Satu kartu pintasan di beranda: ikon, judul, dan keterangan singkat; seluruh kartu bisa diklik.
defineProps<{ href: string; judul: string; keterangan: string; ikon: LucideIcon }>();
</script>

<template>
    <Link
        :href="href"
        class="kartu flex items-start gap-4 text-teks no-underline transition-colors hover:border-utama"
    >
        <span
            class="flex size-12 shrink-0 items-center justify-center rounded-xl bg-utama-muda text-utama"
        >
            <component :is="ikon" :size="24" aria-hidden="true" />
        </span>
        <span class="flex flex-1 flex-col gap-1">
            <span class="font-bold text-utama-gelap">{{ judul }}</span>
            <span class="teks-redup text-base">{{ keterangan }}</span>
        </span>
        <ChevronRight :size="22" class="mt-1 shrink-0 text-utama" aria-hidden="true" />
    </Link>
</template>
