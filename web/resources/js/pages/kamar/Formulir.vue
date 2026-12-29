<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import IsianTeks from '../../components/IsianTeks.vue';
import type { JenisKelaminKamar, Kamar } from '../../features/kamar/kamar';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// KMR-01: tambah kamar baru, atau ubah nomor dan putra/putri kamar yang ada.
const props = defineProps<{ kamar: Kamar | null }>();

const judul = props.kamar ? 'Ubah kamar' : 'Tambah kamar';
const formulir = useForm({
    nomor: props.kamar?.nomor ?? '',
    jenis_kelamin: (props.kamar?.jenisKelamin ?? '') as JenisKelaminKamar | '',
});

function simpan(): void {
    if (props.kamar) {
        formulir.put(`/kamar/${props.kamar.id}`);
        return;
    }
    formulir.post('/kamar');
}
</script>

<template>
    <Head :title="judul" />
    <LayoutUtama>
        <div class="max-w-lg">
            <h1 class="judul-halaman">{{ judul }}</h1>
            <form class="mt-6 space-y-4" novalidate @submit.prevent="simpan">
                <IsianTeks
                    id="nomor"
                    v-model="formulir.nomor"
                    label="Nomor kamar"
                    :galat="formulir.errors.nomor"
                />
                <fieldset>
                    <legend class="label-isian">Kamar untuk</legend>
                    <label class="mr-4"
                        ><input v-model="formulir.jenis_kelamin" type="radio" value="L" />
                        Putra</label
                    >
                    <label
                        ><input v-model="formulir.jenis_kelamin" type="radio" value="P" />
                        Putri</label
                    >
                    <p v-if="formulir.errors.jenis_kelamin" class="pesan-galat">
                        {{ formulir.errors.jenis_kelamin }}
                    </p>
                </fieldset>
                <div class="flex items-center gap-4">
                    <button
                        type="submit"
                        class="tombol tombol-utama"
                        :disabled="formulir.processing"
                    >
                        Simpan
                    </button>
                    <Link href="/kamar" class="tautan">Batal</Link>
                </div>
            </form>
        </div>
    </LayoutUtama>
</template>
