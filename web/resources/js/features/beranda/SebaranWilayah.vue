<script setup lang="ts">
import { computed } from 'vue';
import { type JumlahWilayah, formatAngka, persenBatang } from './ringkasan';

// Wilayah dengan santri terbanyak (D-68): Admin per kab/kota, DPD per kecamatan.
const props = defineProps<{ tingkat: 'kabkota' | 'kecamatan'; wilayah: JumlahWilayah[] }>();

const judul = computed(() =>
    props.tingkat === 'kabkota' ? 'Kab/kota terbanyak' : 'Kecamatan terbanyak',
);
const terbesar = computed(() => Math.max(0, ...props.wilayah.map((satu) => satu.jumlah)));
</script>

<template>
    <section class="kartu space-y-4" aria-labelledby="judul-sebaran">
        <h2 id="judul-sebaran" class="judul-bagian">{{ judul }}</h2>
        <p v-if="wilayah.length === 0" class="teks-redup">Belum ada santri dengan domisili.</p>
        <ol v-else class="space-y-4">
            <li v-for="satu in wilayah" :key="satu.nama" class="space-y-1">
                <div class="flex justify-between gap-3">
                    <span class="font-bold">{{ satu.nama }}</span>
                    <span>{{ formatAngka(satu.jumlah) }} santri</span>
                </div>
                <div class="h-3 rounded-full bg-utama-muda" aria-hidden="true">
                    <div
                        class="h-full rounded-full bg-utama"
                        :style="{ width: `${persenBatang(satu.jumlah, terbesar)}%` }"
                    />
                </div>
            </li>
        </ol>
    </section>
</template>
