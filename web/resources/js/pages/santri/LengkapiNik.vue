<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import IsianTeks from '../../components/IsianTeks.vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// NIK-03, OP-04, D-74: melengkapi NIK santri yang belum punya NIK, terutama santri data lama.
// Persetujuan UU PDP diminta bila santri belum punya. Izin baru bisa terbit setelah NIK valid.
const props = defineProps<{
    santri: { id: string; nama: string };
    perluPersetujuan: boolean;
    pemilikNik: string | null;
}>();

const formulir = useForm({ nik: '', persetujuan: false });

function simpan(): void {
    formulir.post(`/santri/${props.santri.id}/nik`);
}
</script>

<template>
    <Head title="Lengkapi NIK" />
    <LayoutUtama>
        <Link :href="`/santri/${santri.id}`" class="tautan">Kembali ke profil</Link>
        <h1 class="judul-halaman">Lengkapi NIK: {{ santri.nama }}</h1>
        <p>NIK dicek dengan jenis kelamin dan tanggal lahir santri yang sudah tercatat.</p>
        <Link v-if="pemilikNik" :href="`/santri/${pemilikNik}`" class="tautan">
            Buka profil santri pemilik NIK ini
        </Link>
        <form class="flex max-w-md flex-col gap-4" novalidate @submit.prevent="simpan">
            <IsianTeks id="nik" v-model="formulir.nik" label="NIK" :galat="formulir.errors.nik" />
            <div v-if="perluPersetujuan">
                <label class="flex items-start gap-2">
                    <input v-model="formulir.persetujuan" type="checkbox" class="mt-1" />
                    Santri menyetujui data pribadinya diolah untuk keperluan Baitul Mustaqin
                </label>
                <p v-if="formulir.errors.persetujuan" class="pesan-galat">
                    {{ formulir.errors.persetujuan }}
                </p>
            </div>
            <button
                type="submit"
                class="tombol tombol-utama self-start"
                :disabled="formulir.processing"
            >
                Simpan NIK
            </button>
        </form>
    </LayoutUtama>
</template>
