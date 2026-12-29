<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import { type AksiPos, labelJenisAksi } from './aksi-pos';

// Ringkasan satu aksi pos yang ditolak untuk halaman tinjau: kapan, dari mana, oleh siapa, dan
// mengapa ditolak.
defineProps<{ aksi: AksiPos }>();
</script>

<template>
    <dl class="kartu grid gap-x-6 gap-y-3 sm:grid-cols-[max-content_1fr]">
        <dt class="font-bold">Jenis aksi</dt>
        <dd>{{ labelJenisAksi(aksi.jenis) }}</dd>
        <dt class="font-bold">Waktu kejadian</dt>
        <dd>{{ formatTanggalWaktu(aksi.terjadiAt) }}</dd>
        <dt class="font-bold">Perangkat</dt>
        <dd>{{ aksi.perangkat }}</dd>
        <dt class="font-bold">Admin pos</dt>
        <dd>{{ aksi.adminPos ?? '-' }}</dd>
        <dt class="font-bold">Alasan ditolak</dt>
        <dd>{{ aksi.alasan }}</dd>
        <dt class="font-bold">Santri</dt>
        <dd>
            <Link v-if="aksi.santri" :href="`/santri/${aksi.santri.id}`" class="tautan">
                {{ aksi.santri.nama }}
            </Link>
            <span v-if="aksi.santri" class="teks-redup"> · {{ aksi.santri.nomor ?? '-' }}</span>
            <span v-else>-</span>
        </dd>
    </dl>
</template>
