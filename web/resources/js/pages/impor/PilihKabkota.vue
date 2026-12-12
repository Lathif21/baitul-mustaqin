<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import LayoutUtama from '../../layouts/LayoutUtama.vue';
import type { KabkotaPilihan, PencocokanKabkota } from '../../lib/impor';

// IMP-03: Admin memilih kab/kota untuk satu teks data lama, dari saran terdekat atau dari semua
// kab/kota per provinsi.
const props = defineProps<{
    pencocokan: PencocokanKabkota;
    saran: KabkotaPilihan[];
    provinsi: { nama: string; kabkota: KabkotaPilihan[] }[];
}>();

const formulir = useForm({ kode_kabkota: props.pencocokan.kabkota?.kode ?? '' });

function simpan(): void {
    formulir.post(`/impor/kabkota/${props.pencocokan.id}`);
}

function pakaiSaran(kode: string): void {
    formulir.kode_kabkota = kode;
    simpan();
}
</script>

<template>
    <Head title="Pilih kab/kota" />
    <LayoutUtama>
        <Link href="/impor/kabkota" class="tautan">Kembali ke pencocokan kab/kota</Link>
        <h1 class="judul-halaman">Pilih kab/kota</h1>
        <p>
            Teks di data lama: <strong>{{ pencocokan.teks }}</strong> ({{ pencocokan.jumlahBaris }}
            baris)
        </p>
        <p v-if="pencocokan.kabkota" class="teks-redup">
            Sekarang: {{ pencocokan.kabkota.nama }} ({{
                pencocokan.otomatis ? 'otomatis' : 'dipilih Admin'
            }})
        </p>
        <section class="space-y-2">
            <h2 class="judul-bagian">Saran terdekat</h2>
            <div class="flex flex-wrap gap-2">
                <button
                    v-for="satu in saran"
                    :key="satu.kode"
                    type="button"
                    class="tombol"
                    :disabled="formulir.processing"
                    @click="pakaiSaran(satu.kode)"
                >
                    {{ satu.nama }}, {{ satu.namaProvinsi }}
                </button>
            </div>
        </section>
        <form class="space-y-2" @submit.prevent="simpan">
            <label class="flex flex-col gap-1 font-semibold"
                >Kab/kota lain
                <select v-model="formulir.kode_kabkota" class="isian">
                    <option value="" disabled>Pilih kab/kota</option>
                    <optgroup v-for="satu in provinsi" :key="satu.nama" :label="satu.nama">
                        <option
                            v-for="kabkota in satu.kabkota"
                            :key="kabkota.kode"
                            :value="kabkota.kode"
                        >
                            {{ kabkota.nama }}
                        </option>
                    </optgroup>
                </select>
            </label>
            <p v-if="formulir.errors.kode_kabkota" class="pesan-galat">
                {{ formulir.errors.kode_kabkota }}
            </p>
            <button type="submit" class="tombol tombol-utama" :disabled="formulir.processing">
                Simpan
            </button>
        </form>
    </LayoutUtama>
</template>
