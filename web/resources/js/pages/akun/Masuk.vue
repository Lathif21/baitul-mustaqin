<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { Landmark } from 'lucide-vue-next';
import IsianTeks from '../../components/IsianTeks.vue';

const formulir = useForm({ username: '', password: '' });

function masuk(): void {
    formulir.post('/masuk', { onFinish: () => formulir.reset('password') });
}
</script>

<template>
    <Head title="Masuk" />
    <main class="mx-auto flex min-h-screen max-w-md flex-col justify-center px-4 py-12">
        <div class="kartu p-8 shadow-sm">
            <div
                class="mb-6 flex size-14 items-center justify-center rounded-2xl bg-utama text-white"
            >
                <Landmark :size="30" aria-hidden="true" />
            </div>
            <h1 class="judul-halaman">Baitul Mustaqin</h1>
            <p class="teks-redup mt-1">Masuk dengan akun Admin atau DPD.</p>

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
                    class="tombol tombol-utama w-full"
                    :disabled="formulir.processing"
                >
                    Masuk
                </button>
            </form>
        </div>
    </main>
</template>
