<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import LayoutUtama from '../../layouts/LayoutUtama.vue';
import IsianTeks from '../../components/IsianTeks.vue';

const props = defineProps<{ akun: { id: string; username: string; namaTampilan: string } }>();

const formulir = useForm({ password: '', password_confirmation: '' });

function simpan(): void {
    formulir.put(`/akun/${props.akun.id}/password`, {
        onFinish: () => formulir.reset(),
    });
}
</script>

<template>
    <Head title="Reset password" />
    <LayoutUtama>
        <div class="max-w-lg">
            <h1 class="text-2xl font-semibold">Reset password</h1>
            <p class="mt-1 text-gray-600">{{ akun.namaTampilan }} ({{ akun.username }})</p>
            <form class="mt-6 space-y-4" novalidate @submit.prevent="simpan">
                <IsianTeks
                    id="password"
                    v-model="formulir.password"
                    label="Password baru (minimal 10 karakter)"
                    jenis="password"
                    autocomplete="new-password"
                    :galat="formulir.errors.password"
                />
                <IsianTeks
                    id="password_confirmation"
                    v-model="formulir.password_confirmation"
                    label="Ulangi password baru"
                    jenis="password"
                    autocomplete="new-password"
                />
                <div class="flex items-center gap-4">
                    <button
                        type="submit"
                        class="rounded bg-teal-700 px-4 py-2 text-white"
                        :disabled="formulir.processing"
                    >
                        Simpan
                    </button>
                    <Link href="/akun" class="underline">Batal</Link>
                </div>
            </form>
        </div>
    </LayoutUtama>
</template>
