<script setup lang="ts">
import IsianTeks from '../../components/IsianTeks.vue';
import PilihWilayah, { type DaftarWilayah, type Terpilih } from './PilihWilayah.vue';

// Isian domisili yang sama di pendaftaran, pindah domisili, dan koreksi alamat (SAN-01, SAN-04).
export type GalatDomisili = { kode_desa?: string; rt?: string; rw?: string };

defineProps<{ wilayah: DaftarWilayah; tetap: boolean; galat: GalatDomisili }>();
const emit = defineEmits<{ pilih: [terpilih: Terpilih] }>();
const kodeDesa = defineModel<string>('kodeDesa', { required: true });
const alamat = defineModel<string>('alamat', { required: true });
const rt = defineModel<string>('rt', { required: true });
const rw = defineModel<string>('rw', { required: true });
</script>

<template>
    <PilihWilayah
        v-model="kodeDesa"
        :wilayah="wilayah"
        :tetap="tetap"
        :galat="galat.kode_desa"
        @pilih="emit('pilih', $event)"
    />
    <IsianTeks id="alamat_detail" v-model="alamat" label="Alamat (jalan, dusun, nomor rumah)" />
    <div class="grid grid-cols-2 gap-4">
        <IsianTeks id="rt" v-model="rt" label="RT" :galat="galat.rt" />
        <IsianTeks id="rw" v-model="rw" label="RW" :galat="galat.rw" />
    </div>
</template>
