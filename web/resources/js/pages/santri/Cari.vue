<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import { IsianTanggal, formatTanggal } from '@baitul-mustaqin/ui';
import IsianTeks from '../../components/IsianTeks.vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// SAN-03: cari dengan nomor santri, NIK, atau sebagian nama + tanggal lahir. Kata kunci dikirim
// lewat POST dan disimpan di sesi, tidak pernah di URL (D-61).
type BarisSantri = {
    id: string;
    nomor: string | null;
    nama: string;
    jenisKelamin: 'L' | 'P';
    tanggalLahir: string | null;
    kabkota: string | null;
};

const props = defineProps<{
    isian: { kata: string; tanggalLahir: string | null } | null;
    hasil: { santri: BarisSantri[]; adaLainnya: boolean } | null;
}>();

const formulir = useForm({
    kata: props.isian?.kata ?? '',
    tanggal_lahir: props.isian?.tanggalLahir ?? '',
});

const LABEL_JENIS_KELAMIN = { L: 'Laki-laki', P: 'Perempuan' } as const;

function cari(): void {
    formulir.post('/santri/cari');
}
</script>

<template>
    <Head title="Cari santri" />
    <LayoutUtama>
        <h1 class="text-2xl font-semibold">Cari santri</h1>
        <form class="flex max-w-3xl flex-wrap items-start gap-4" novalidate @submit.prevent="cari">
            <IsianTeks
                id="kata"
                v-model="formulir.kata"
                label="Nomor santri, NIK, atau nama"
                :galat="formulir.errors.kata"
            />
            <div>
                <IsianTanggal v-model="formulir.tanggal_lahir" label="Tanggal lahir (untuk nama)" />
                <p v-if="formulir.errors.tanggal_lahir" class="text-sm text-red-700">
                    {{ formulir.errors.tanggal_lahir }}
                </p>
            </div>
            <button
                type="submit"
                class="mt-5 rounded bg-teal-700 px-4 py-2 text-white"
                :disabled="formulir.processing"
            >
                Cari
            </button>
        </form>
        <template v-if="hasil">
            <p v-if="hasil.santri.length === 0">Tidak ada santri yang cocok di wilayah Anda.</p>
            <table v-else class="w-full text-left">
                <thead>
                    <tr class="border-b">
                        <th class="py-2">Nomor santri</th>
                        <th>Nama</th>
                        <th>Jenis kelamin</th>
                        <th>Tanggal lahir</th>
                        <th>Kab/kota</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="santri in hasil.santri" :key="santri.id" class="border-b">
                        <td class="py-2">{{ santri.nomor ?? '-' }}</td>
                        <td>
                            <Link :href="`/santri/${santri.id}`" class="underline">
                                {{ santri.nama }}
                            </Link>
                        </td>
                        <td>{{ LABEL_JENIS_KELAMIN[santri.jenisKelamin] }}</td>
                        <td>
                            {{ santri.tanggalLahir ? formatTanggal(santri.tanggalLahir) : '-' }}
                        </td>
                        <td>{{ santri.kabkota ?? '-' }}</td>
                    </tr>
                </tbody>
            </table>
            <p v-if="hasil.adaLainnya" role="status">
                Lebih dari 50 santri cocok. Ketik nama lebih lengkap.
            </p>
        </template>
    </LayoutUtama>
</template>
