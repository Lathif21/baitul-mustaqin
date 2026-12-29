<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { computed } from 'vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';
import type { PencocokanKabkota } from '../../lib/impor';

// IMP-03: teks kab/kota data lama yang belum cocok diputuskan Admin; satu keputusan berlaku untuk
// semua baris dengan teks yang sama. Keputusan yang sudah ada bisa dikoreksi.
const props = defineProps<{ pencocokan: PencocokanKabkota[] }>();

const antrean = computed(() => props.pencocokan.filter((satu) => satu.kabkota === null));
const sudahCocok = computed(() => props.pencocokan.filter((satu) => satu.kabkota !== null));
</script>

<template>
    <Head title="Pencocokan kab/kota" />
    <LayoutUtama>
        <Link href="/impor" class="tautan">Kembali ke impor data lama</Link>
        <h1 class="judul-halaman">Pencocokan kab/kota</h1>
        <section class="space-y-2">
            <h2 class="judul-bagian">Belum cocok ({{ antrean.length }})</h2>
            <div class="bingkai-tabel">
                <table class="tabel">
                    <thead>
                        <tr>
                            <th>Teks di data lama</th>
                            <th>Baris</th>
                            <th><span class="sr-only">Aksi</span></th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="satu in antrean" :key="satu.id" class="border-b">
                            <td>{{ satu.teks }}</td>
                            <td>{{ satu.jumlahBaris }}</td>
                            <td>
                                <Link :href="`/impor/kabkota/${satu.id}`" class="tautan">
                                    Pilih kab/kota
                                </Link>
                            </td>
                        </tr>
                        <tr v-if="antrean.length === 0">
                            <td colspan="3" class="teks-redup">Semua teks sudah cocok.</td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </section>
        <section class="space-y-2">
            <h2 class="judul-bagian">Sudah cocok ({{ sudahCocok.length }})</h2>
            <div class="bingkai-tabel">
                <table class="tabel">
                    <thead>
                        <tr>
                            <th>Teks di data lama</th>
                            <th>Kab/kota</th>
                            <th>Diputuskan</th>
                            <th>Baris</th>
                            <th><span class="sr-only">Aksi</span></th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="satu in sudahCocok" :key="satu.id" class="border-b">
                            <td>{{ satu.teks }}</td>
                            <td>{{ satu.kabkota?.nama }}</td>
                            <td>{{ satu.otomatis ? 'Otomatis' : 'Admin' }}</td>
                            <td>{{ satu.jumlahBaris }}</td>
                            <td>
                                <Link :href="`/impor/kabkota/${satu.id}`" class="tautan">
                                    Ubah
                                </Link>
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </section>
    </LayoutUtama>
</template>
