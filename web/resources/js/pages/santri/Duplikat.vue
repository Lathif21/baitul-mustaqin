<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import LayoutUtama from '../../layouts/LayoutUtama.vue';
import { type BarisDuplikat, LABEL_ALASAN_DUPLIKAT } from '../../features/santri/duplikat';

// SAN-07, D-72: calon duplikat yang belum diputuskan, dalam wilayah pengguna. Admin memutuskan di
// halaman perbandingan; DPD hanya melihat.
defineProps<{ pasangan: BarisDuplikat[] }>();
</script>

<template>
    <Head title="Calon duplikat" />
    <LayoutUtama>
        <h1 class="judul-halaman">Calon duplikat</h1>
        <p class="teks-redup">
            Pasangan santri dengan nama dan tanggal lahir sama, atau NIK yang sama dengan nomor
            identitas lama santri lain. Tidak ada yang digabung otomatis.
        </p>
        <p v-if="pasangan.length === 0">Tidak ada calon duplikat di wilayah Anda.</p>
        <div v-else class="bingkai-tabel">
            <table class="tabel">
                <thead>
                    <tr>
                        <th>Santri pertama</th>
                        <th>Santri kedua</th>
                        <th>Alasan</th>
                        <th><span class="sr-only">Aksi</span></th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="satu in pasangan" :key="satu.id" class="border-b">
                        <td>{{ satu.santriA.nama }} ({{ satu.santriA.nomor ?? 'tanpa nomor' }})</td>
                        <td>{{ satu.santriB.nama }} ({{ satu.santriB.nomor ?? 'tanpa nomor' }})</td>
                        <td>{{ LABEL_ALASAN_DUPLIKAT[satu.alasan] }}</td>
                        <td>
                            <Link :href="`/santri/duplikat/${satu.id}`" class="tautan">
                                Bandingkan
                            </Link>
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>
    </LayoutUtama>
</template>
