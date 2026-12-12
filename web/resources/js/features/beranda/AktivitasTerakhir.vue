<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import { labelAksi } from '../../lib/label-log';
import type { Aktivitas } from './ringkasan';

// Lima entri log terakhir, hanya untuk Admin (D-68); rinciannya ada di halaman log.
defineProps<{ aktivitas: Aktivitas[] }>();
</script>

<template>
    <section class="kartu space-y-4" aria-labelledby="judul-aktivitas">
        <h2 id="judul-aktivitas" class="judul-bagian">Aktivitas terakhir</h2>
        <p v-if="aktivitas.length === 0" class="teks-redup">Belum ada aktivitas.</p>
        <ul v-else class="divide-y divide-garis">
            <li
                v-for="(satu, indeks) in aktivitas"
                :key="indeks"
                class="space-y-1 py-3 first:pt-0 last:pb-0"
            >
                <p class="font-bold">{{ labelAksi(satu.aksi) }}</p>
                <p class="teks-redup text-base">
                    {{ satu.pelaku ?? 'Sistem' }} · {{ formatTanggalWaktu(satu.waktu) }}
                </p>
            </li>
        </ul>
        <Link href="/log" class="tautan inline-block">Semua aktivitas</Link>
    </section>
</template>
