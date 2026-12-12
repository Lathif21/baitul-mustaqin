<script setup lang="ts">
import { Head, Link, useForm, usePage } from '@inertiajs/vue3';
import { formatHariTanggal } from '@baitul-mustaqin/ui';
import { ClipboardList, FileUp, Search, UserPlus } from 'lucide-vue-next';
import { computed } from 'vue';
import IsianTeks from '../components/IsianTeks.vue';
import PintasanBeranda from '../components/PintasanBeranda.vue';
import LayoutUtama from '../layouts/LayoutUtama.vue';
import type { PropsBersama } from '../lib/props-bersama';

// Beranda tahap A: sapaan, cari cepat, dan pintasan. Ringkasan angka santri menyusul.
const halaman = usePage<PropsBersama>();
const pengguna = computed(() => halaman.props.pengguna);
const hariIni = formatHariTanggal(new Date().toISOString());

// Cari cepat memakai pencarian santri yang sama (SAN-03): kata kunci lewat POST, tidak di URL.
const formulir = useForm({ kata: '', tanggal_lahir: '' });

function cari(): void {
    formulir.post('/santri/cari');
}
</script>

<template>
    <Head title="Beranda" />
    <LayoutUtama>
        <header class="space-y-1">
            <h1 class="judul-halaman">Assalamu'alaikum, {{ pengguna?.namaTampilan }}</h1>
            <p class="teks-redup">{{ hariIni }}</p>
        </header>

        <section class="kartu space-y-4" aria-labelledby="judul-cari-cepat">
            <h2 id="judul-cari-cepat" class="judul-bagian">Cari santri</h2>
            <form class="flex flex-wrap items-start gap-4" novalidate @submit.prevent="cari">
                <div class="min-w-64 flex-1">
                    <IsianTeks
                        id="kata"
                        v-model="formulir.kata"
                        label="Nomor santri atau NIK"
                        :galat="formulir.errors.kata"
                    />
                </div>
                <button
                    type="submit"
                    class="tombol tombol-utama sm:mt-8"
                    :disabled="formulir.processing"
                >
                    <Search :size="20" aria-hidden="true" />
                    Cari
                </button>
            </form>
            <Link href="/santri/cari" class="tautan inline-block">
                Mencari dengan nama? Pakai nama dan tanggal lahir
            </Link>
        </section>

        <section class="space-y-4" aria-labelledby="judul-pintasan">
            <h2 id="judul-pintasan" class="judul-bagian">Pintasan</h2>
            <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
                <PintasanBeranda
                    href="/santri/baru"
                    judul="Pendaftaran santri baru"
                    keterangan="Isi data diri, domisili, foto, dan persetujuan."
                    :ikon="UserPlus"
                />
                <PintasanBeranda
                    href="/santri?belum_diisi=true"
                    judul="Lengkapi kedatangan sebelumnya"
                    keterangan="Santri yang jumlah kedatangan sebelumnya belum diisi."
                    :ikon="ClipboardList"
                />
                <PintasanBeranda
                    v-if="pengguna?.isAdmin"
                    href="/impor"
                    judul="Unggah file data lama"
                    keterangan="Baca file Excel santri 1998–2016."
                    :ikon="FileUp"
                />
            </div>
        </section>
    </LayoutUtama>
</template>
