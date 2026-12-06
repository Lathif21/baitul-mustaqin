<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';

defineProps<{ namaTampilan: string; isAdmin: boolean }>();

function keluar(): void {
    router.post('/keluar');
}
</script>

<template>
    <Head title="Beranda" />
    <main class="mx-auto max-w-xl p-8">
        <h1 class="text-2xl font-semibold">Baitul Mustaqin</h1>
        <p class="mt-2 text-gray-600">Selamat datang, {{ namaTampilan }}.</p>
        <nav v-if="isAdmin" class="mt-4 flex gap-4">
            <Link href="/akun" class="underline">Kelola akun</Link>
            <Link href="/log" class="underline">Log aktivitas</Link>
        </nav>
        <button type="button" class="mt-6 rounded border px-4 py-2" @click="keluar">Keluar</button>
    </main>
</template>
