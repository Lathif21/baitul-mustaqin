<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';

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
            <div>
                <label for="username" class="block text-sm font-medium">Username</label>
                <input
                    id="username"
                    v-model="formulir.username"
                    type="text"
                    autocomplete="username"
                    autofocus
                    required
                    class="mt-1 w-full rounded border px-3 py-2"
                    :aria-invalid="formulir.errors.username ? 'true' : undefined"
                    aria-describedby="username-galat"
                />
                <p
                    v-if="formulir.errors.username"
                    id="username-galat"
                    class="mt-1 text-sm text-red-700"
                >
                    {{ formulir.errors.username }}
                </p>
            </div>
            <div>
                <label for="password" class="block text-sm font-medium">Password</label>
                <input
                    id="password"
                    v-model="formulir.password"
                    type="password"
                    autocomplete="current-password"
                    required
                    class="mt-1 w-full rounded border px-3 py-2"
                    :aria-invalid="formulir.errors.password ? 'true' : undefined"
                    aria-describedby="password-galat"
                />
                <p
                    v-if="formulir.errors.password"
                    id="password-galat"
                    class="mt-1 text-sm text-red-700"
                >
                    {{ formulir.errors.password }}
                </p>
            </div>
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
