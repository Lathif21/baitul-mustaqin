<script setup lang="ts">
// Domisili bertingkat: provinsi → kab/kota → kecamatan → desa. Memilih satu tingkat meminta
// pilihan tingkat berikutnya ke server; untuk DPD provinsi dan kab/kota sudah tetap.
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
function pilih(tingkat: Tingkat, event: Event): void {
    const kode = (event.target as HTMLSelectElement).value || null;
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
        <label class="flex flex-col gap-1 font-semibold">
            Provinsi
            <select
                class="isian mt-1"
                :value="wilayah.terpilih.provinsi ?? ''"
                :disabled="tetap"
                @change="pilih('provinsi', $event)"
            >
                <option value="">Pilih provinsi</option>
                <option v-for="satu in wilayah.provinsi" :key="satu.kode" :value="satu.kode">
                    {{ satu.nama }}
                </option>
            </select>
        </label>
        <label class="flex flex-col gap-1 font-semibold">
            Kab/kota
            <select
                class="isian mt-1"
                :value="wilayah.terpilih.kabkota ?? ''"
                :disabled="tetap"
                @change="pilih('kabkota', $event)"
            >
                <option value="">Pilih kab/kota</option>
                <option v-for="satu in wilayah.kabkota" :key="satu.kode" :value="satu.kode">
                    {{ satu.nama }}
                </option>
            </select>
        </label>
        <label class="flex flex-col gap-1 font-semibold">
            Kecamatan
            <select
                class="isian mt-1"
                :value="wilayah.terpilih.kecamatan ?? ''"
                @change="pilih('kecamatan', $event)"
            >
                <option value="">Pilih kecamatan</option>
                <option v-for="satu in wilayah.kecamatan" :key="satu.kode" :value="satu.kode">
                    {{ satu.nama }}
                </option>
            </select>
        </label>
        <label class="flex flex-col gap-1 font-semibold">
            Desa/kelurahan
            <select v-model="kodeDesa" class="isian mt-1">
                <option value="">Pilih desa/kelurahan</option>
                <option v-for="satu in wilayah.desa" :key="satu.kode" :value="satu.kode">
                    {{ satu.nama }}
                </option>
            </select>
        </label>
        <p v-if="galat" class="pesan-galat sm:col-span-2">{{ galat }}</p>
    </fieldset>
</template>
