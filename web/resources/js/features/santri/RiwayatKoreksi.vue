<script setup lang="ts">
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import { LABEL_KOLOM_KOREKSI, type Koreksi } from './kedatangan';

// KED-04: koreksi yang tersimpan permanen, terbaru lebih dulu.
defineProps<{ koreksi: Koreksi[] }>();
</script>

<template>
    <section class="space-y-2">
        <h2 class="font-semibold">Riwayat koreksi</h2>
        <div class="bingkai-tabel">
            <table class="tabel">
                <thead>
                    <tr>
                        <th>Dikoreksi</th>
                        <th>Kolom</th>
                        <th>Sebelum</th>
                        <th>Sesudah</th>
                        <th>Alasan</th>
                        <th>Oleh</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="(satu, indeks) in koreksi" :key="indeks">
                        <td class="whitespace-nowrap">{{ formatTanggalWaktu(satu.waktu) }}</td>
                        <td>{{ LABEL_KOLOM_KOREKSI[satu.kolom] }}</td>
                        <td class="whitespace-nowrap">{{ formatTanggalWaktu(satu.nilaiLama) }}</td>
                        <td class="whitespace-nowrap">{{ formatTanggalWaktu(satu.nilaiBaru) }}</td>
                        <td>{{ satu.alasan }}</td>
                        <td>{{ satu.oleh ?? '-' }}</td>
                    </tr>
                </tbody>
            </table>
        </div>
    </section>
</template>
