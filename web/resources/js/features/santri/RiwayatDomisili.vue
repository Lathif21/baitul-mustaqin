<script setup lang="ts">
import { formatTanggal } from '@baitul-mustaqin/ui';
import { teksDomisili, type Domisili } from './teks-domisili';

// SAN-04: riwayat domisili, terbaru lebih dulu; tanpa tanggal akhir = domisili terkini.
export type BarisRiwayat = {
    domisili: Domisili;
    berlakuSejak: string;
    berlakuSampai: string | null;
};

defineProps<{ riwayat: BarisRiwayat[] }>();
</script>

<template>
    <section>
        <h2 class="text-lg font-semibold">Riwayat domisili</h2>
        <table class="w-full text-left">
            <thead>
                <tr class="border-b">
                    <th class="py-2">Berlaku</th>
                    <th>Domisili</th>
                </tr>
            </thead>
            <tbody>
                <tr v-for="baris in riwayat" :key="baris.berlakuSejak" class="border-b">
                    <td class="py-2 whitespace-nowrap">
                        {{ formatTanggal(baris.berlakuSejak) }} –
                        {{ baris.berlakuSampai ? formatTanggal(baris.berlakuSampai) : 'sekarang' }}
                    </td>
                    <td>{{ teksDomisili(baris.domisili) }}</td>
                </tr>
            </tbody>
        </table>
    </section>
</template>
