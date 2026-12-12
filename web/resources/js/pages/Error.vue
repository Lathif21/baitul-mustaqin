<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { computed } from 'vue';

// Server mengirim `error.status`; pesan bawaan framework (bahasa Inggris) tidak ditampilkan.
const props = defineProps<{ error: { status: number } }>();

const pesan: Record<number, { judul: string; isi: string }> = {
    403: { judul: 'Akses ditolak', isi: 'Akun Anda tidak berhak membuka halaman ini.' },
    404: { judul: 'Halaman tidak ditemukan', isi: 'Alamat ini tidak ada atau sudah dipindah.' },
    419: { judul: 'Sesi berakhir', isi: 'Muat ulang halaman, lalu coba lagi.' },
    429: { judul: 'Terlalu banyak permintaan', isi: 'Tunggu sebentar, lalu coba lagi.' },
    503: { judul: 'Sedang dalam perawatan', isi: 'Aplikasi akan kembali sebentar lagi.' },
};

const umum = { judul: 'Terjadi kesalahan', isi: 'Coba lagi nanti. Bila berulang, hubungi Admin.' };
const tampil = computed(() => pesan[props.error.status] ?? umum);
</script>

<template>
    <Head :title="tampil.judul" />
    <main class="mx-auto flex min-h-screen max-w-xl flex-col justify-center px-4 py-12">
        <div class="kartu space-y-3 p-8">
            <p class="teks-redup">Kode {{ error.status }}</p>
            <h1 class="judul-halaman">{{ tampil.judul }}</h1>
            <p>{{ tampil.isi }}</p>
            <Link href="/" class="tautan inline-block">Kembali ke beranda</Link>
        </div>
    </main>
</template>
