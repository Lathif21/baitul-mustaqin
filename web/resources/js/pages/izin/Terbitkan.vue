<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import { formatTanggal, formatTanggalWaktu } from '@baitul-mustaqin/ui';
import type { IzinSantri } from '../../features/izin/izin';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// IZN-01, D-20: DPD atau Admin menerbitkan izin untuk satu scan masuk, berlaku 30 hari. Bila jeda
// 1 bulan belum terpenuhi, halaman memperingatkan dengan tanggal paling awal boleh masuk.
const props = defineProps<{
    santri: { id: string; nomor: string | null; nama: string; kabkota: string | null };
    izin: IzinSantri;
    /** Tanggal paling awal boleh masuk (YYYY-MM-DD) bila jeda belum terpenuhi. */
    bolehMasuk: string | null;
}>();

const formulir = useForm({});

function terbitkan(): void {
    formulir.post(`/santri/${props.santri.id}/izin`);
}
</script>

<template>
    <Head title="Terbitkan izin" />
    <LayoutUtama>
        <h1 class="judul-halaman">Terbitkan izin</h1>
        <section class="kartu space-y-1">
            <p class="text-xl font-bold">{{ santri.nama }}</p>
            <p class="teks-redup">
                {{ santri.nomor ?? 'Belum bernomor' }} · {{ santri.kabkota ?? '-' }}
            </p>
        </section>
        <p v-if="izin.aktif" class="kotak-info">
            Santri ini sudah punya izin aktif yang berlaku sampai
            {{ formatTanggalWaktu(izin.aktif.kedaluwarsaAt) }}.
        </p>
        <p v-else-if="izin.penolakan" class="kotak-galat" role="alert">
            {{ izin.penolakan.pesan }}
        </p>
        <form v-else class="kartu space-y-4" @submit.prevent="terbitkan">
            <p v-if="bolehMasuk" class="kotak-peringatan">
                Jeda 1 bulan setelah kedatangan terakhir belum terpenuhi. Santri paling awal boleh
                masuk pada {{ formatTanggal(bolehMasuk) }}; scan masuk sebelum tanggal itu akan
                ditolak.
            </p>
            <p>Izin berlaku untuk satu kali scan masuk dan kedaluwarsa 30 hari setelah terbit.</p>
            <button type="submit" class="tombol tombol-utama" :disabled="formulir.processing">
                Terbitkan izin
            </button>
        </form>
        <Link :href="`/santri/${santri.id}`" class="tautan inline-block">Kembali ke profil</Link>
    </LayoutUtama>
</template>
