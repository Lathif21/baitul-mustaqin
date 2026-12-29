<script setup lang="ts">
import { formatLama, formatTanggalWaktu } from '@baitul-mustaqin/ui';
import type { DataKedatanganAktif } from './kedatangan';

// SAN-05, D-82: santri sedang di pondok: kamar, sejak kapan, dan barang yang dititipkan di loker.
defineProps<{ aktif: DataKedatanganAktif }>();
</script>

<template>
    <div class="mt-4 space-y-2">
        <h3 class="font-semibold">Sedang di pondok</h3>
        <dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
            <dt class="teks-redup">Kamar</dt>
            <dd>{{ aktif.kamar }}</dd>
            <dt class="teks-redup">Masuk</dt>
            <dd>{{ formatTanggalWaktu(aktif.waktuMasuk) }} ({{ formatLama(aktif.lama) }})</dd>
            <dt class="teks-redup">Penitipan</dt>
            <dd v-if="aktif.penitipan">
                Loker {{ aktif.penitipan.loker }}, dititipkan
                {{ formatTanggalWaktu(aktif.penitipan.dititipkanAt) }}
            </dd>
            <dd v-else>Tidak menitipkan barang</dd>
        </dl>
        <ul v-if="aktif.penitipan" aria-label="Barang titipan" class="list-disc pl-6">
            <li v-for="(barang, indeks) in aktif.penitipan.barang" :key="indeks">
                {{ barang.jenis }} × {{ barang.jumlah }}
                <span v-if="barang.keterangan" class="teks-redup">({{ barang.keterangan }})</span>
            </li>
        </ul>
    </div>
</template>
