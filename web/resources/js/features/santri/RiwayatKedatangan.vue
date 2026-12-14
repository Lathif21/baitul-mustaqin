<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { formatLama, formatTanggalWaktu } from '@baitul-mustaqin/ui';
import type { BarisKedatangan } from './kedatangan';

// SAN-05, D-82: kedatangan di sistem, terbaru lebih dulu, dengan urutan (KED-03) dan alasan keluar
// sebelum seminggu (OP-01). Admin bisa mengoreksi waktunya (KED-04) dan mencatat kejadian
// penitipannya (TTP-04).
defineProps<{ riwayat: BarisKedatangan[]; bolehUbah: boolean }>();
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
                        <th v-if="bolehUbah"><span class="sr-only">Tindakan</span></th>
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
                        <td v-if="bolehUbah" class="space-x-3 whitespace-nowrap">
                            <Link :href="`/kedatangan/${baris.id}/koreksi`" class="tautan">
                                Koreksi
                            </Link>
                            <Link
                                v-if="baris.penitipanId"
                                :href="`/penitipan/${baris.penitipanId}/kejadian`"
                                class="tautan"
                            >
                                Kejadian penitipan
                            </Link>
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>
    </div>
</template>
