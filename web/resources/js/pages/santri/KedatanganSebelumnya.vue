<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';
import IsianTeks from '../../components/IsianTeks.vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// SAN-06, D-63: Admin mengisi atau mengoreksi jumlah kedatangan sebelumnya; kosong = belum diisi.
// Di atas batas wajar OP-09 (dari server) halaman memperingatkan, tetapi tetap bisa menyimpan.
const props = defineProps<{
    santri: { id: string; nama: string };
    jumlah: number | null;
    perluCek: boolean;
    batasWajar: number | null;
}>();

const formulir = useForm({ jumlah: props.jumlah === null ? '' : String(props.jumlah) });

const isMelebihiBatas = computed(() => {
    const jumlah = Number(formulir.jumlah);
    return props.batasWajar !== null && formulir.jumlah !== '' && jumlah > props.batasWajar;
});

function simpan(): void {
    formulir.post(`/santri/${props.santri.id}/kedatangan-sebelumnya`);
}
</script>

<template>
    <Head title="Kedatangan sebelumnya" />
    <LayoutUtama>
        <Link :href="`/santri/${santri.id}`" class="underline">Kembali ke profil</Link>
        <h1 class="text-2xl font-semibold">Kedatangan sebelumnya: {{ santri.nama }}</h1>
        <p>Jumlah kedatangan sebelum memakai sistem ini. Kosongkan bila belum diketahui.</p>
        <p v-if="perluCek" role="status">
            Jumlah dari data lama ditandai perlu dicek. Menyimpan menghapus tanda ini.
        </p>
        <form class="flex max-w-md flex-col gap-4" novalidate @submit.prevent="simpan">
            <IsianTeks
                id="jumlah"
                v-model="formulir.jumlah"
                label="Jumlah kedatangan sebelumnya"
                :galat="formulir.errors.jumlah"
            />
            <p v-if="isMelebihiBatas" role="alert" class="text-amber-800">
                Melebihi batas wajar ({{ batasWajar }} kali sejak tanggal masuk pertama). Periksa
                lagi sebelum menyimpan.
            </p>
            <button
                type="submit"
                class="self-start rounded bg-teal-700 px-4 py-2 text-white"
                :disabled="formulir.processing"
            >
                Simpan
            </button>
        </form>
    </LayoutUtama>
</template>
