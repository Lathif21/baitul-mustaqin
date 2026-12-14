<script setup lang="ts">
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import { LABEL_JENIS_KEJADIAN, type Kejadian } from './kejadian';

// TTP-04: kejadian yang tercatat, terbaru lebih dulu.
defineProps<{ kejadian: Kejadian[] }>();
</script>

<template>
    <section class="space-y-2">
        <h2 class="font-semibold">Kejadian tercatat</h2>
        <div class="bingkai-tabel">
            <table class="tabel">
                <thead>
                    <tr>
                        <th>Dicatat</th>
                        <th>Jenis</th>
                        <th>Keterangan</th>
                        <th>Oleh</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="(satu, indeks) in kejadian" :key="indeks">
                        <td class="whitespace-nowrap">{{ formatTanggalWaktu(satu.waktu) }}</td>
                        <td>{{ LABEL_JENIS_KEJADIAN[satu.jenis] }}</td>
                        <td>{{ satu.keterangan }}</td>
                        <td>{{ satu.oleh ?? '-' }}</td>
                    </tr>
                </tbody>
            </table>
        </div>
    </section>
</template>
