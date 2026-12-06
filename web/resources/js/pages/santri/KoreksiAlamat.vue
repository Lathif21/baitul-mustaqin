<script setup lang="ts">
import { Head, Link, router, useForm } from '@inertiajs/vue3';
import IsianDomisili from '../../features/santri/IsianDomisili.vue';
import type { DaftarWilayah, Terpilih } from '../../features/santri/PilihWilayah.vue';
import { headerPilihanWilayah } from '../../features/santri/pilihan-wilayah';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// SAN-04, D-62: koreksi alamat mengubah domisili terkini tanpa riwayat baru; tanggal berlakunya
// tetap. DPD hanya bisa memilih desa di kab/kota-nya sendiri.
type IsianAwal = {
    kodeDesa: string | null;
    alamat: string | null;
    rt: string | null;
    rw: string | null;
};

const props = defineProps<{
    santri: { id: string; nama: string };
    isian: IsianAwal | null;
    wilayah: DaftarWilayah;
    wilayahTetap: boolean;
}>();

const formulir = useForm({
    kode_desa: props.isian?.kodeDesa ?? '',
    alamat_detail: props.isian?.alamat ?? '',
    rt: props.isian?.rt ?? '',
    rw: props.isian?.rw ?? '',
});

function muatWilayah(terpilih: Terpilih): void {
    router.reload({ only: ['wilayah'], headers: headerPilihanWilayah(terpilih) });
}

function simpan(): void {
    formulir.post(`/santri/${props.santri.id}/domisili/koreksi`, { preserveScroll: true });
}
</script>

<template>
    <Head title="Koreksi alamat" />
    <LayoutUtama>
        <Link :href="`/santri/${santri.id}`" class="underline">Kembali ke ringkasan</Link>
        <h1 class="text-2xl font-semibold">Koreksi alamat: {{ santri.nama }}</h1>
        <p class="text-sm text-gray-700">
            Untuk santri yang pindah rumah, pakai "Pindah domisili" agar alamat lama tersimpan di
            riwayat.
        </p>
        <form class="max-w-2xl space-y-4" novalidate @submit.prevent="simpan">
            <IsianDomisili
                v-model:kode-desa="formulir.kode_desa"
                v-model:alamat="formulir.alamat_detail"
                v-model:rt="formulir.rt"
                v-model:rw="formulir.rw"
                :wilayah="wilayah"
                :tetap="wilayahTetap"
                :galat="formulir.errors"
                @pilih="muatWilayah"
            />
            <button
                type="submit"
                class="rounded bg-teal-700 px-4 py-2 text-white"
                :disabled="formulir.processing"
            >
                Simpan koreksi
            </button>
        </form>
    </LayoutUtama>
</template>
