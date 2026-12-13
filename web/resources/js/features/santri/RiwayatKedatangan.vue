<script setup lang="ts">
import { formatLama, formatTanggalWaktu } from '@baitul-mustaqin/ui';
import type { BarisKedatangan } from './kedatangan';

// SAN-05, D-82: kedatangan di sistem, terbaru lebih dulu, dengan urutan (KED-03) dan alasan keluar
// sebelum seminggu (OP-01).
defineProps<{ riwayat: BarisKedatangan[] }>();
</script>

<template>
    <div class="mt-4 space-y-2">
        <h3 class="font-semibold">Riwayat kedatangan</h3>
        <div class="bingkai-tabel">
            <table class="tabel">
                <thead>
                    <tr>
                        <th>Urutan</th>
                        <th>Masuk</th>
                        <th>Keluar</th>
                        <th>Lama</th>
                        <th>Kamar</th>
                        <th>Alasan keluar awal</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="baris in riwayat" :key="baris.id">
                        <td>{{ baris.urutan }}</td>
                        <td class="whitespace-nowrap">
                            {{ formatTanggalWaktu(baris.waktuMasuk) }}
                        </td>
                        <td class="whitespace-nowrap">
                            {{
                                baris.waktuKeluar
                                    ? formatTanggalWaktu(baris.waktuKeluar)
                                    : 'Masih di pondok'
                            }}
                        </td>
                        <td class="whitespace-nowrap">{{ formatLama(baris.lama) }}</td>
                        <td>{{ baris.kamar }}</td>
                        <td>{{ baris.alasanKeluarAwal ?? '-' }}</td>
                    </tr>
                </tbody>
            </table>
        </div>
    </div>
</template>
