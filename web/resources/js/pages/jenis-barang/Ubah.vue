<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import IsianTeks from '../../components/IsianTeks.vue';
import type { JenisBarang } from '../../features/penitipan/penitipan';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// D-77: ganti nama jenis barang; riwayat penitipan ikut memakai nama baru.
const props = defineProps<{ jenisBarang: JenisBarang }>();

const formulir = useForm({ nama: props.jenisBarang.nama });

function simpan(): void {
    formulir.put(`/jenis-barang/${props.jenisBarang.id}`);
}
</script>

<template>
    <Head title="Ganti nama jenis barang" />
    <LayoutUtama>
        <div class="max-w-lg">
            <h1 class="judul-halaman">Ganti nama jenis barang</h1>
            <form class="mt-6 space-y-4" novalidate @submit.prevent="simpan">
                <IsianTeks
                    id="nama"
                    v-model="formulir.nama"
                    label="Nama jenis barang"
                    :galat="formulir.errors.nama"
                />
                <div class="flex items-center gap-4">
                    <button
                        type="submit"
                        class="tombol tombol-utama"
                        :disabled="formulir.processing"
                    >
                        Simpan
                    </button>
                    <Link href="/jenis-barang" class="tautan">Batal</Link>
                </div>
            </form>
        </div>
    </LayoutUtama>
</template>
