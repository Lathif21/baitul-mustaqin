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
    <section class="space-y-3">
        <h2 class="judul-bagian">Riwayat domisili</h2>
        <div class="bingkai-tabel">
            <table class="tabel">
                <thead>
                    <tr>
                        <th>Berlaku</th>
                        <th>Domisili</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="baris in riwayat" :key="baris.berlakuSejak">
                        <td class="whitespace-nowrap">
                            {{ formatTanggal(baris.berlakuSejak) }} –
                            {{
                                baris.berlakuSampai
                                    ? formatTanggal(baris.berlakuSampai)
                                    : 'sekarang'
                            }}
                        </td>
                        <td>{{ teksDomisili(baris.domisili) }}</td>
                    </tr>
                </tbody>
            </table>
        </div>
    </section>
</template>
