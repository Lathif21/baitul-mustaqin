<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import IsianTeks from '../../components/IsianTeks.vue';
import type { JenisBarang } from '../../features/penitipan/penitipan';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// D-77: jenis barang titipan. Tidak dihapus karena dipakai riwayat penitipan; hanya ganti nama.
defineProps<{ jenisBarang: JenisBarang[] }>();

const formulir = useForm({ nama: '' });

function tambah(): void {
    formulir.post('/jenis-barang', { preserveScroll: true, onSuccess: () => formulir.reset() });
}
</script>

<template>
    <Head title="Jenis barang" />
    <LayoutUtama>
        <h1 class="judul-halaman">Jenis barang</h1>
        <form class="mt-6 flex max-w-lg items-end gap-4" novalidate @submit.prevent="tambah">
            <div class="grow">
                <IsianTeks
                    id="nama"
                    v-model="formulir.nama"
                    label="Jenis barang baru"
                    :galat="formulir.errors.nama"
                />
            </div>
            <button type="submit" class="tombol tombol-utama" :disabled="formulir.processing">
                Tambah
            </button>
        </form>
        <p v-if="jenisBarang.length === 0" class="teks-redup mt-6">Belum ada jenis barang.</p>
        <div v-else class="bingkai-tabel mt-6">
            <table class="tabel">
                <thead>
                    <tr>
                        <th>Nama</th>
                        <th><span class="sr-only">Aksi</span></th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="satu in jenisBarang" :key="satu.id" class="border-b">
                        <td>{{ satu.nama }}</td>
                        <td class="text-right">
                            <Link :href="`/jenis-barang/${satu.id}/ubah`" class="tautan"
                                >Ganti nama</Link
                            >
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>
    </LayoutUtama>
</template>
