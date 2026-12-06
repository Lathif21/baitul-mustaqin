<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import PesanKilat from '../../components/PesanKilat.vue';

interface BarisAkun {
    id: string;
    username: string;
    namaTampilan: string;
    role: 'admin' | 'dpd';
    namaDpd: string | null;
    aktif: boolean;
}

defineProps<{ akun: BarisAkun[]; penggunaId: string }>();

const namaRole: Record<BarisAkun['role'], string> = { admin: 'Admin', dpd: 'DPD' };

function ubahStatus(akun: BarisAkun): void {
    const aksi = akun.aktif ? 'nonaktifkan' : 'aktifkan';
    router.post(`/akun/${akun.id}/${aksi}`, {}, { preserveScroll: true });
}
</script>

<template>
    <Head title="Kelola akun" />
    <main class="mx-auto max-w-4xl space-y-4 p-8">
        <div class="flex items-center justify-between">
            <h1 class="text-2xl font-semibold">Kelola akun</h1>
            <Link href="/akun/buat" class="rounded bg-teal-700 px-4 py-2 text-white"
                >Tambah akun</Link
            >
        </div>
        <PesanKilat />
        <table class="w-full text-left">
            <thead>
                <tr class="border-b">
                    <th class="py-2">Username</th>
                    <th>Nama</th>
                    <th>Jenis</th>
                    <th>DPD</th>
                    <th>Status</th>
                    <th><span class="sr-only">Aksi</span></th>
                </tr>
            </thead>
            <tbody>
                <tr v-for="satu in akun" :key="satu.id" class="border-b">
                    <td class="py-2">{{ satu.username }}</td>
                    <td>{{ satu.namaTampilan }}</td>
                    <td>{{ namaRole[satu.role] }}</td>
                    <td>{{ satu.namaDpd ?? '–' }}</td>
                    <td>{{ satu.aktif ? 'Aktif' : 'Nonaktif' }}</td>
                    <td class="space-x-3 text-right">
                        <Link :href="`/akun/${satu.id}/password`" class="underline"
                            >Reset password</Link
                        >
                        <button
                            v-if="satu.id !== penggunaId"
                            type="button"
                            class="underline"
                            @click="ubahStatus(satu)"
                        >
                            {{ satu.aktif ? 'Nonaktifkan' : 'Aktifkan' }}
                        </button>
                    </td>
                </tr>
            </tbody>
        </table>
        <Link href="/" class="underline">Kembali ke beranda</Link>
    </main>
</template>
