<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import type { SantriBaru } from './ringkasan';

// Lima santri baru yang terakhir didaftarkan dalam cakupan pengguna (D-68).
defineProps<{ santri: SantriBaru[] }>();
</script>

<template>
    <section class="kartu space-y-4" aria-labelledby="judul-santri-baru">
        <h2 id="judul-santri-baru" class="judul-bagian">Santri baru terakhir</h2>
        <p v-if="santri.length === 0" class="teks-redup">Belum ada santri baru.</p>
        <ul v-else class="divide-y divide-garis">
            <li v-for="satu in santri" :key="satu.id" class="space-y-1 py-3 first:pt-0 last:pb-0">
                <Link :href="`/santri/${satu.id}`" class="tautan font-bold">{{ satu.nama }}</Link>
                <p class="teks-redup text-base">
                    {{ satu.nomor ?? '-' }} · {{ satu.kabkota ?? '-' }} ·
                    {{ formatTanggalWaktu(satu.waktu) }}
                </p>
            </li>
        </ul>
    </section>
</template>
