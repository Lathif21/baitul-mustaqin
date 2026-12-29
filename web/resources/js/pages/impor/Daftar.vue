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
        <h1 class="judul-halaman">Impor data lama</h1>
        <Link href="/impor/kabkota" class="tautan">Pencocokan kab/kota</Link>
        <form class="space-y-2" @submit.prevent="unggah">
            <label class="flex flex-col gap-1 font-semibold"
                >File Excel (.xls atau .xlsx, maksimal 10 MB)
                <input type="file" accept=".xls,.xlsx" @change="pilihFile" />
            </label>
            <p v-if="formulir.errors.file" class="pesan-galat">
                {{ formulir.errors.file }}
            </p>
            <button type="submit" class="tombol tombol-utama" :disabled="formulir.processing">
                Unggah dan baca
            </button>
        </form>
        <div class="bingkai-tabel">
            <table class="tabel">
                <thead>
                    <tr>
                        <th>Diunggah</th>
                        <th>File</th>
                        <th>Status</th>
                        <th>Terbaca</th>
                        <th>Baru</th>
                        <th>Diperbarui</th>
                        <th>Perlu cek</th>
                        <th>Gagal</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="satu in batch" :key="satu.id" class="border-b">
                        <td>
                            <Link :href="`/impor/${satu.id}`" class="tautan">
                                {{ formatTanggalWaktu(satu.dibuat) }}
                            </Link>
                        </td>
                        <td>{{ satu.namaFile }}</td>
                        <td>{{ labelStatusBatch[satu.status] }}</td>
                        <td>{{ satu.terbaca }}</td>
                        <td>{{ satu.baru }}</td>
                        <td>{{ satu.diperbarui }}</td>
                        <td>{{ satu.perluCek }}</td>
                        <td>{{ satu.gagal }}</td>
                    </tr>
                    <tr v-if="batch.length === 0">
                        <td colspan="8" class="teks-redup">Belum ada impor.</td>
                    </tr>
                </tbody>
            </table>
        </div>
    </LayoutUtama>
</template>
