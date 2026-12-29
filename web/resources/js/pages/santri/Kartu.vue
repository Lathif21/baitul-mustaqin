<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { ref } from 'vue';
import type { IsiKartu } from '../../features/kartu/kartu';
import KartuSantri from '../../features/kartu/KartuSantri.vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// KRT-01, OP-05, OP-06: Admin melihat kartu lalu mencetaknya lewat dialog cetak browser ke printer
// kartu PVC. Server mencatat cetak dulu (log `kartu_dicetak`), baru dialog cetak dibuka.
const props = defineProps<{ kartu: IsiKartu; alasan: string[] }>();

const galat = ref<string | null>(null);
const memproses = ref(false);

function cetak(): void {
    galat.value = null;
    router.post(
        `/santri/${props.kartu.santriId}/kartu/cetak`,
        {},
        {
            preserveScroll: true,
            onStart: () => (memproses.value = true),
            onFinish: () => (memproses.value = false),
            onSuccess: () => window.print(),
            onError: (galatServer) => (galat.value = galatServer.kartu ?? null),
        },
    );
}
</script>

<template>
    <Head title="Kartu santri" />
    <LayoutUtama>
        <div class="halaman-kartu__layar">
            <Link :href="`/santri/${kartu.santriId}`" class="tautan">Kembali ke profil santri</Link>
            <h1 class="judul-halaman">Kartu santri</h1>
            <ul v-if="alasan.length > 0" class="mt-2 list-inside list-disc">
                <li v-for="satu in alasan" :key="satu">{{ satu }}</li>
            </ul>
            <p v-if="galat" class="pesan-galat" role="alert">{{ galat }}</p>
        </div>
        <div class="halaman-kartu__cetak my-4">
            <KartuSantri :kartu="kartu" />
        </div>
        <button
            type="button"
            class="tombol tombol-utama halaman-kartu__layar"
            :disabled="alasan.length > 0 || memproses"
            @click="cetak"
        >
            Cetak
        </button>
    </LayoutUtama>
</template>

<style>
/* Halaman bernama `kartu` agar ukuran CR80 tidak berlaku untuk cetak halaman lain. */
@page kartu {
    size: 85.6mm 54mm;
    margin: 0;
}

@media print {
    body:has(.halaman-kartu__cetak) * {
        visibility: hidden;
    }

    .halaman-kartu__cetak,
    .halaman-kartu__cetak * {
        visibility: visible;
    }

    .halaman-kartu__cetak {
        page: kartu;
        position: fixed;
        top: 0;
        left: 0;
        margin: 0;
    }
}
</style>
