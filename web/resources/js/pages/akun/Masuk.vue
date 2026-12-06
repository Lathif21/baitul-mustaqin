<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import IsianTeks from '../../components/IsianTeks.vue';

const formulir = useForm({ username: '', password: '' });

function masuk(): void {
    formulir.post('/masuk', { onFinish: () => formulir.reset('password') });
}
</script>

<template>
    <Head title="Masuk" />
    <main class="mx-auto mt-24 max-w-sm p-8">
        <h1 class="text-2xl font-semibold">Baitul Mustaqin</h1>
        <p class="mt-1 text-gray-600">Masuk dengan akun Admin atau DPD.</p>

        <form class="mt-6 space-y-4" novalidate @submit.prevent="masuk">
            <IsianTeks
                id="username"
                v-model="formulir.username"
                label="Username"
                autocomplete="username"
                :galat="formulir.errors.username"
            />
            <IsianTeks
                id="password"
                v-model="formulir.password"
                label="Password"
                jenis="password"
                autocomplete="current-password"
                :galat="formulir.errors.password"
            />
            <button
                type="submit"
                class="w-full rounded bg-teal-700 px-4 py-2 font-medium text-white disabled:opacity-60"
                :disabled="formulir.processing"
            >
                Masuk
            </button>
        </form>
    </main>
</template>
