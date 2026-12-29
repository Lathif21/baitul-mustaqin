<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { type Kamar, labelJenisKamar } from '../../features/kamar/kamar';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// KMR-01: master kamar, dengan tautan riwayat penghuni (KMR-02). Kamar tidak dihapus; kamar
// nonaktif tidak muncul saat scan masuk.
defineProps<{ kamar: Kamar[] }>();

function ubahStatus(kamar: Kamar): void {
    const aksi = kamar.aktif ? 'nonaktifkan' : 'aktifkan';
    router.post(`/kamar/${kamar.id}/${aksi}`, {}, { preserveScroll: true });
}
</script>

<template>
    <Head title="Kamar" />
    <LayoutUtama>
        <div class="flex items-center justify-between">
            <h1 class="judul-halaman">Kamar</h1>
            <Link href="/kamar/baru" class="tombol tombol-utama">Tambah kamar</Link>
        </div>
        <p v-if="kamar.length === 0" class="teks-redup">Belum ada kamar.</p>
        <div v-else class="bingkai-tabel">
            <table class="tabel">
                <thead>
                    <tr>
                        <th>Nomor</th>
                        <th>Untuk</th>
                        <th>Status</th>
                        <th><span class="sr-only">Aksi</span></th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="satu in kamar" :key="satu.id" class="border-b">
                        <td>{{ satu.nomor }}</td>
                        <td>{{ labelJenisKamar[satu.jenisKelamin] }}</td>
                        <td>
                            <span
                                class="label-status"
                                :class="satu.aktif ? 'label-baik' : 'label-perhatian'"
                                >{{ satu.aktif ? 'Aktif' : 'Nonaktif' }}</span
                            >
                        </td>
                        <td class="space-x-3 text-right">
                            <Link :href="`/kamar/${satu.id}/riwayat`" class="tautan">Riwayat</Link>
                            <Link :href="`/kamar/${satu.id}/ubah`" class="tautan">Ubah</Link>
                            <button type="button" class="tautan" @click="ubahStatus(satu)">
                                {{ satu.aktif ? 'Nonaktifkan' : 'Aktifkan' }}
                            </button>
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>
    </LayoutUtama>
</template>
