<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import IsianTeks from '../../components/IsianTeks.vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// AUTH-05: Admin memberi nama perangkat pos; tokennya tampil sekali di halaman berikutnya.
const formulir = useForm({ nama: '' });

function simpan(): void {
    formulir.post('/perangkat');
}
</script>

<template>
    <Head title="Daftarkan perangkat" />
    <LayoutUtama>
        <div class="max-w-lg">
            <h1 class="judul-halaman">Daftarkan perangkat pos</h1>
            <form class="mt-6 space-y-4" novalidate @submit.prevent="simpan">
                <IsianTeks
                    id="nama"
                    v-model="formulir.nama"
                    label="Nama perangkat (misalnya Pos Utama)"
                    :galat="formulir.errors.nama"
                />
                <div class="flex items-center gap-4">
                    <button
                        type="submit"
                        class="tombol tombol-utama"
                        :disabled="formulir.processing"
                    >
                        Daftarkan
                    </button>
                    <Link href="/perangkat" class="tautan">Batal</Link>
                </div>
            </form>
        </div>
    </LayoutUtama>
</template>
