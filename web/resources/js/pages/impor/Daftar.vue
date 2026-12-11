<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import LayoutUtama from '../../layouts/LayoutUtama.vue';
import { type BatchImpor, labelStatusBatch } from '../../lib/impor';

// IMP-01: Admin mengunggah file data lama (.xls/.xlsx); file dibaca di latar, lalu halaman
// kemajuan terbuka.
defineProps<{ batch: BatchImpor[] }>();

const formulir = useForm({ file: null as File | null });

function pilihFile(event: Event): void {
    const isian = event.target as HTMLInputElement;
    formulir.file = isian.files?.[0] ?? null;
}

function unggah(): void {
    formulir.post('/impor', { forceFormData: true });
}
</script>

<template>
    <Head title="Impor data lama" />
    <LayoutUtama>
        <h1 class="text-2xl font-semibold">Impor data lama</h1>
        <form class="space-y-2" @submit.prevent="unggah">
            <label class="flex flex-col gap-1 text-sm"
                >File Excel (.xls atau .xlsx, maksimal 10 MB)
                <input type="file" accept=".xls,.xlsx" @change="pilihFile" />
            </label>
            <p v-if="formulir.errors.file" class="text-sm text-red-700">
                {{ formulir.errors.file }}
            </p>
            <button
                type="submit"
                class="rounded bg-teal-700 px-4 py-2 text-white"
                :disabled="formulir.processing"
            >
                Unggah dan baca
            </button>
        </form>
        <table class="w-full text-left">
            <thead>
                <tr class="border-b">
                    <th class="py-2">Diunggah</th>
                    <th>File</th>
                    <th>Status</th>
                    <th>Terbaca</th>
                    <th>Gagal</th>
                </tr>
            </thead>
            <tbody>
                <tr v-for="satu in batch" :key="satu.id" class="border-b">
                    <td class="py-2">
                        <Link :href="`/impor/${satu.id}`" class="underline">
                            {{ formatTanggalWaktu(satu.dibuat) }}
                        </Link>
                    </td>
                    <td>{{ satu.namaFile }}</td>
                    <td>{{ labelStatusBatch[satu.status] }}</td>
                    <td>{{ satu.terbaca }}</td>
                    <td>{{ satu.gagal }}</td>
                </tr>
                <tr v-if="batch.length === 0">
                    <td colspan="5" class="py-4 text-gray-600">Belum ada impor.</td>
                </tr>
            </tbody>
        </table>
    </LayoutUtama>
</template>
