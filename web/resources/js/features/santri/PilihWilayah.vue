<script setup lang="ts">
import { IsianPilihan } from '@baitul-mustaqin/ui';

// Domisili bertingkat: provinsi → kab/kota → kecamatan → desa. Memilih satu tingkat meminta
// pilihan tingkat berikutnya ke server; untuk DPD provinsi dan kab/kota sudah tetap. Setiap
// tingkat punya kotak cari karena daftarnya panjang (WIL-02).
export type PilihanWilayah = { kode: string; nama: string };
export type Terpilih = {
    provinsi: string | null;
    kabkota: string | null;
    kecamatan: string | null;
};
export type DaftarWilayah = {
    provinsi: PilihanWilayah[];
    kabkota: PilihanWilayah[];
    kecamatan: PilihanWilayah[];
    desa: PilihanWilayah[];
    terpilih: Terpilih;
};

const props = defineProps<{ wilayah: DaftarWilayah; tetap: boolean; galat?: string }>();
const emit = defineEmits<{ pilih: [terpilih: Terpilih] }>();
const kodeDesa = defineModel<string>({ required: true });

type Tingkat = keyof Terpilih;

/** Tingkat yang diubah mengosongkan tingkat di bawahnya. */
function pilih(tingkat: Tingkat, kodePilihan: string): void {
    const kode = kodePilihan || null;
    const lama = props.wilayah.terpilih;
    const terpilih: Record<Tingkat, Terpilih> = {
        provinsi: { provinsi: kode, kabkota: null, kecamatan: null },
        kabkota: { ...lama, kabkota: kode, kecamatan: null },
        kecamatan: { ...lama, kecamatan: kode },
    };
    kodeDesa.value = '';
    emit('pilih', terpilih[tingkat]);
}
</script>

<template>
    <fieldset class="grid gap-3 sm:grid-cols-2">
        <legend class="label-isian">Domisili</legend>
        <IsianPilihan
            label="Provinsi"
            kosong="Pilih provinsi"
            :pilihan="wilayah.provinsi"
            :model-value="wilayah.terpilih.provinsi ?? ''"
            :disabled="tetap"
            @update:model-value="pilih('provinsi', $event)"
        />
        <IsianPilihan
            label="Kab/kota"
            kosong="Pilih kab/kota"
            :pilihan="wilayah.kabkota"
            :model-value="wilayah.terpilih.kabkota ?? ''"
            :disabled="tetap"
            @update:model-value="pilih('kabkota', $event)"
        />
        <IsianPilihan
            label="Kecamatan"
            kosong="Pilih kecamatan"
            :pilihan="wilayah.kecamatan"
            :model-value="wilayah.terpilih.kecamatan ?? ''"
            @update:model-value="pilih('kecamatan', $event)"
        />
        <IsianPilihan
            v-model="kodeDesa"
            label="Desa/kelurahan"
            kosong="Pilih desa/kelurahan"
            :pilihan="wilayah.desa"
        />
        <p v-if="galat" class="pesan-galat sm:col-span-2">{{ galat }}</p>
    </fieldset>
</template>
