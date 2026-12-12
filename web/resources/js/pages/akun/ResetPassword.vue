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
            <h1 class="judul-halaman">Reset password</h1>
            <p class="teks-redup mt-1">{{ akun.namaTampilan }} ({{ akun.username }})</p>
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
                        class="tombol tombol-utama"
                        :disabled="formulir.processing"
                    >
                        Simpan
                    </button>
                    <Link href="/akun" class="tautan">Batal</Link>
                </div>
            </form>
        </div>
    </LayoutUtama>
</template>
