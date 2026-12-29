<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import type { Perangkat } from '../../features/perangkat/perangkat';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// AUTH-05: daftar perangkat pos dan status token sinkronnya.
defineProps<{ perangkat: Perangkat[] }>();
</script>

<template>
    <Head title="Perangkat pos" />
    <LayoutUtama>
        <div class="flex items-center justify-between">
            <h1 class="judul-halaman">Perangkat pos</h1>
            <Link href="/perangkat/baru" class="tombol tombol-utama">Daftarkan perangkat</Link>
        </div>
        <p v-if="perangkat.length === 0" class="teks-redup">Belum ada perangkat terdaftar.</p>
        <div v-else class="bingkai-tabel">
            <table class="tabel">
                <thead>
                    <tr>
                        <th>Nama</th>
                        <th>Terakhir sinkron</th>
                        <th>Token</th>
                        <th><span class="sr-only">Aksi</span></th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="satu in perangkat" :key="satu.id" class="border-b">
                        <td>{{ satu.nama }}</td>
                        <td>
                            {{
                                satu.terakhirSinkronAt
                                    ? formatTanggalWaktu(satu.terakhirSinkronAt)
                                    : 'Belum pernah'
                            }}
                        </td>
                        <td>
                            <span
                                class="label-status"
                                :class="satu.isTokenDicabut ? 'label-perhatian' : 'label-baik'"
                                >{{ satu.isTokenDicabut ? 'Dicabut' : 'Aktif' }}</span
                            >
                        </td>
                        <td class="text-right">
                            <Link :href="`/perangkat/${satu.id}`" class="tautan">Rincian</Link>
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>
    </LayoutUtama>
</template>
