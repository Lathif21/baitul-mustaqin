<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import { CalendarClock } from 'lucide-vue-next';
import { type PeringatanEnamMinggu, formatAngka, labelEnamMinggu } from './ringkasan';

// Santri yang besok atau sudah mencapai 6 minggu di pondok (KED-05, D-02), paling lama dulu.
defineProps<{ santri: PeringatanEnamMinggu[] }>();
</script>

<template>
    <section class="kotak-peringatan space-y-3" aria-labelledby="judul-enam-minggu">
        <h2 id="judul-enam-minggu" class="judul-bagian flex items-center gap-2">
            <CalendarClock :size="22" aria-hidden="true" />
            {{ formatAngka(santri.length) }} santri mencapai 6 minggu di pondok
        </h2>
        <ul class="divide-y divide-garis">
            <li
                v-for="satu in santri"
                :key="satu.santriId"
                class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 py-3 first:pt-0 last:pb-0"
            >
                <div class="space-y-1">
                    <Link :href="`/santri/${satu.santriId}`" class="tautan font-bold">
                        {{ satu.nama }}
                    </Link>
                    <p class="teks-redup text-base">
                        {{ satu.nomor ?? '-' }} · Kamar {{ satu.kamar }} · Masuk
                        {{ formatTanggalWaktu(satu.waktuMasuk) }}
                    </p>
                </div>
                <strong>{{ labelEnamMinggu(satu) }}</strong>
            </li>
        </ul>
    </section>
</template>
