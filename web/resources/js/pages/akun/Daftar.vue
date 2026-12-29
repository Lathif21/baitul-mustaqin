<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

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
    <LayoutUtama>
        <div class="flex items-center justify-between">
            <h1 class="judul-halaman">Kelola akun</h1>
            <Link href="/akun/buat" class="tombol tombol-utama">Tambah akun</Link>
        </div>
        <div class="bingkai-tabel">
            <table class="tabel">
                <thead>
                    <tr>
                        <th>Username</th>
                        <th>Nama</th>
                        <th>Jenis</th>
                        <th>DPD</th>
                        <th>Status</th>
                        <th><span class="sr-only">Aksi</span></th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="satu in akun" :key="satu.id" class="border-b">
                        <td>{{ satu.username }}</td>
                        <td>{{ satu.namaTampilan }}</td>
                        <td>{{ namaRole[satu.role] }}</td>
                        <td>{{ satu.namaDpd ?? '–' }}</td>
                        <td>
                            <span
                                class="label-status"
                                :class="satu.aktif ? 'label-baik' : 'label-perhatian'"
                                >{{ satu.aktif ? 'Aktif' : 'Nonaktif' }}</span
                            >
                        </td>
                        <td class="space-x-3 text-right">
                            <Link :href="`/akun/${satu.id}/password`" class="tautan"
                                >Reset password</Link
                            >
                            <button
                                v-if="satu.id !== penggunaId"
                                type="button"
                                class="tautan"
                                @click="ubahStatus(satu)"
                            >
                                {{ satu.aktif ? 'Nonaktifkan' : 'Aktifkan' }}
                            </button>
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>
    </LayoutUtama>
</template>
