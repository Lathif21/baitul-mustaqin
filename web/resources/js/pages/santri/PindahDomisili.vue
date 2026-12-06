<script setup lang="ts">
import { Head, Link, router, useForm } from '@inertiajs/vue3';
import { IsianTanggal } from '@baitul-mustaqin/ui';
import { computed } from 'vue';
import IsianDomisili from '../../features/santri/IsianDomisili.vue';
import type { DaftarWilayah, Terpilih } from '../../features/santri/PilihWilayah.vue';
import { headerPilihanWilayah } from '../../features/santri/pilihan-wilayah';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// SAN-04, D-62: domisili lama ditutup sehari sebelum tanggal pindah dan masuk riwayat.
// DPD boleh memilih kab/kota lain; peringatan muncul karena santri lalu keluar dari wilayahnya.
const props = defineProps<{
    santri: { id: string; nama: string };
    wilayah: DaftarWilayah;
    kabkotaPengguna: string | null;
    hariIni: string;
}>();

const formulir = useForm({
    tanggal_pindah: props.hariIni,
    kode_desa: '',
    alamat_detail: '',
    rt: '',
    rw: '',
});

const isKeluarWilayah = computed(() => {
    const tujuan = props.wilayah.terpilih.kabkota;
    return props.kabkotaPengguna !== null && tujuan !== null && tujuan !== props.kabkotaPengguna;
});

function muatWilayah(terpilih: Terpilih): void {
    router.reload({ only: ['wilayah'], headers: headerPilihanWilayah(terpilih) });
}

function simpan(): void {
    formulir.post(`/santri/${props.santri.id}/domisili/pindah`, { preserveScroll: true });
}
</script>

<template>
    <Head title="Pindah domisili" />
    <LayoutUtama>
        <Link :href="`/santri/${santri.id}`" class="underline">Kembali ke ringkasan</Link>
        <h1 class="text-2xl font-semibold">Pindah domisili: {{ santri.nama }}</h1>
        <form class="max-w-2xl space-y-4" novalidate @submit.prevent="simpan">
            <div>
                <IsianTanggal v-model="formulir.tanggal_pindah" label="Tanggal pindah" />
                <p v-if="formulir.errors.tanggal_pindah" class="text-sm text-red-700">
                    {{ formulir.errors.tanggal_pindah }}
                </p>
            </div>
            <IsianDomisili
                v-model:kode-desa="formulir.kode_desa"
                v-model:alamat="formulir.alamat_detail"
                v-model:rt="formulir.rt"
                v-model:rw="formulir.rw"
                :wilayah="wilayah"
                :tetap="false"
                :galat="formulir.errors"
                @pilih="muatWilayah"
            />
            <p v-if="isKeluarWilayah" role="alert" class="rounded border border-amber-600 p-3">
                Kab/kota tujuan di luar wilayah Anda. Setelah disimpan, santri ini tidak lagi
                terlihat oleh Anda.
            </p>
            <button
                type="submit"
                class="rounded bg-teal-700 px-4 py-2 text-white"
                :disabled="formulir.processing"
            >
                Simpan pindah domisili
            </button>
        </form>
    </LayoutUtama>
</template>
