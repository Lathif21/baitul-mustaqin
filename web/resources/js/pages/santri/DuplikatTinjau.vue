<script setup lang="ts">
import { Head, Link, useForm, router } from '@inertiajs/vue3';
import { formatTanggal } from '@baitul-mustaqin/ui';
import LayoutUtama from '../../layouts/LayoutUtama.vue';
import {
    type PasanganDuplikat,
    type SantriPasangan,
    LABEL_ALASAN_DUPLIKAT,
} from '../../features/santri/duplikat';

// SAN-07, OP-10, D-72: perbandingan satu pasangan. Admin memilih santri yang dipertahankan; santri
// lain dihapus lunak dan isian kosong santri terpilih dilengkapi dari datanya. Nomor santri dan
// domisili santri terpilih tidak berubah.
const props = defineProps<{ pasangan: PasanganDuplikat; bolehMemutuskan: boolean }>();

const form = useForm<{ dipertahankan: 'a' | 'b' | '' }>({ dipertahankan: '' });

function gabungkan() {
    form.post(`/santri/duplikat/${props.pasangan.id}/gabung`);
}

function bukanDuplikat() {
    router.post(`/santri/duplikat/${props.pasangan.id}/bukan-duplikat`);
}

function lahir(santri: SantriPasangan): string {
    return santri.tanggalLahir ? formatTanggal(santri.tanggalLahir) : '-';
}

const kolom = [
    { kunci: 'a', judul: 'Santri pertama' },
    { kunci: 'b', judul: 'Santri kedua' },
] as const;

function santriDari(kunci: 'a' | 'b'): SantriPasangan {
    return kunci === 'a' ? props.pasangan.santriA : props.pasangan.santriB;
}
</script>

<template>
    <Head title="Bandingkan calon duplikat" />
    <LayoutUtama>
        <h1 class="judul-halaman">Bandingkan calon duplikat</h1>
        <p>{{ LABEL_ALASAN_DUPLIKAT[pasangan.alasan] }}.</p>
        <div class="grid gap-4 md:grid-cols-2">
            <section
                v-for="k in kolom"
                :key="k.kunci"
                class="kartu space-y-2"
                :aria-label="k.judul"
            >
                <h2 class="judul-bagian">{{ k.judul }}</h2>
                <dl class="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
                    <dt class="teks-redup">Nama</dt>
                    <dd>{{ santriDari(k.kunci).nama }}</dd>
                    <dt class="teks-redup">Nomor santri</dt>
                    <dd>{{ santriDari(k.kunci).nomor ?? 'Belum ada' }}</dd>
                    <dt class="teks-redup">Jenis kelamin</dt>
                    <dd>
                        {{ santriDari(k.kunci).jenisKelamin === 'L' ? 'Laki-laki' : 'Perempuan' }}
                    </dd>
                    <dt class="teks-redup">Tanggal lahir</dt>
                    <dd>{{ lahir(santriDari(k.kunci)) }}</dd>
                    <dt class="teks-redup">Kab/kota</dt>
                    <dd>{{ santriDari(k.kunci).kabkota ?? '-' }}</dd>
                </dl>
                <Link :href="`/santri/${santriDari(k.kunci).id}`" class="tautan">Lihat profil</Link>
            </section>
        </div>
        <form v-if="bolehMemutuskan" class="flex flex-col gap-4" @submit.prevent="gabungkan">
            <fieldset class="flex flex-col gap-2">
                <legend class="font-bold">Santri yang dipertahankan</legend>
                <label v-for="k in kolom" :key="k.kunci" class="flex items-center gap-2">
                    <input v-model="form.dipertahankan" type="radio" :value="k.kunci" />
                    {{ k.judul }}: {{ santriDari(k.kunci).nama }} ({{
                        santriDari(k.kunci).nomor ?? 'tanpa nomor'
                    }})
                </label>
                <p v-if="form.errors.dipertahankan" class="pesan-galat">
                    {{ form.errors.dipertahankan }}
                </p>
            </fieldset>
            <p class="teks-redup">
                Santri lain dihapus dari daftar dan nomornya tidak dipakai lagi. Isian yang kosong
                pada santri yang dipertahankan dilengkapi dari santri lain.
            </p>
            <div class="flex flex-wrap gap-2">
                <button
                    type="submit"
                    class="tombol tombol-utama"
                    :disabled="form.dipertahankan === '' || form.processing"
                >
                    Gabungkan
                </button>
                <button type="button" class="tombol tombol-garis" @click="bukanDuplikat">
                    Bukan duplikat
                </button>
            </div>
        </form>
        <Link href="/santri/duplikat" class="tautan">Kembali ke daftar calon duplikat</Link>
    </LayoutUtama>
</template>
