<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import PesanKilat from '../components/PesanKilat.vue';
import type { PropsBersama } from '../lib/props-bersama';

// Kerangka halaman setelah login (UI-02): nama aplikasi, menu sesuai role, dan tombol keluar.
const halaman = usePage<PropsBersama>();
const pengguna = computed(() => halaman.props.pengguna);

function keluar(): void {
    router.post('/keluar');
}
</script>

<template>
    <header class="border-b bg-white">
        <div class="mx-auto flex max-w-5xl flex-wrap items-center gap-x-6 gap-y-2 px-8 py-3">
            <Link href="/" class="font-semibold">Baitul Mustaqin</Link>
            <nav aria-label="Menu utama" class="flex flex-wrap gap-4">
                <Link href="/" class="underline">Beranda</Link>
                <Link href="/santri" class="underline">Daftar santri</Link>
                <Link href="/santri/cari" class="underline">Cari santri</Link>
                <Link href="/santri/baru" class="underline">Daftarkan santri</Link>
                <template v-if="pengguna?.isAdmin">
                    <Link href="/akun" class="underline">Kelola akun</Link>
                    <Link href="/log" class="underline">Log aktivitas</Link>
                    <Link href="/impor" class="underline">Impor data lama</Link>
                </template>
            </nav>
            <div class="ml-auto flex items-center gap-4">
                <span class="text-gray-600">{{ pengguna?.namaTampilan }}</span>
                <button type="button" class="rounded border px-3 py-1" @click="keluar">
                    Keluar
                </button>
            </div>
        </div>
    </header>
    <main class="mx-auto max-w-5xl space-y-4 px-8 py-6">
        <PesanKilat />
        <slot />
    </main>
</template>
