<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import LayoutUtama from '../../layouts/LayoutUtama.vue';
import { computed } from 'vue';
import IsianTeks from '../../components/IsianTeks.vue';

interface Kabkota {
    kode: string;
    nama: string;
    provinsi: string;
}

const props = defineProps<{ kabkota: Kabkota[] }>();

const formulir = useForm({
    username: '',
    nama_tampilan: '',
    role: 'dpd' as 'admin' | 'dpd',
    kode_kabkota: '',
    password: '',
    password_confirmation: '',
});

const perProvinsi = computed(() => {
    const kelompok = new Map<string, Kabkota[]>();
    for (const satu of props.kabkota) {
        kelompok.set(satu.provinsi, [...(kelompok.get(satu.provinsi) ?? []), satu]);
    }
    return [...kelompok.entries()];
});

function simpan(): void {
    formulir.post('/akun', {
        onFinish: () => formulir.reset('password', 'password_confirmation'),
    });
}
</script>

<template>
    <Head title="Tambah akun" />
    <LayoutUtama>
        <div class="max-w-lg">
            <h1 class="text-2xl font-semibold">Tambah akun</h1>
            <form class="mt-6 space-y-4" novalidate @submit.prevent="simpan">
                <IsianTeks
                    id="username"
                    v-model="formulir.username"
                    label="Username"
                    :galat="formulir.errors.username"
                />
                <IsianTeks
                    id="nama_tampilan"
                    v-model="formulir.nama_tampilan"
                    label="Nama tampilan"
                    :galat="formulir.errors.nama_tampilan"
                />
                <fieldset>
                    <legend class="text-sm font-medium">Jenis akun</legend>
                    <label class="mr-4"
                        ><input v-model="formulir.role" type="radio" value="dpd" /> DPD</label
                    >
                    <label
                        ><input v-model="formulir.role" type="radio" value="admin" /> Admin</label
                    >
                </fieldset>
                <div v-if="formulir.role === 'dpd'">
                    <label for="kode_kabkota" class="block text-sm font-medium">Kab/kota DPD</label>
                    <select
                        id="kode_kabkota"
                        v-model="formulir.kode_kabkota"
                        class="mt-1 w-full rounded border px-3 py-2"
                    >
                        <option value="" disabled>Pilih kab/kota</option>
                        <optgroup
                            v-for="[provinsi, daftar] in perProvinsi"
                            :key="provinsi"
                            :label="provinsi"
                        >
                            <option v-for="satu in daftar" :key="satu.kode" :value="satu.kode">
                                {{ satu.nama }}
                            </option>
                        </optgroup>
                    </select>
                    <p v-if="formulir.errors.kode_kabkota" class="mt-1 text-sm text-red-700">
                        {{ formulir.errors.kode_kabkota }}
                    </p>
                </div>
                <IsianTeks
                    id="password"
                    v-model="formulir.password"
                    label="Password (minimal 10 karakter)"
                    jenis="password"
                    autocomplete="new-password"
                    :galat="formulir.errors.password"
                />
                <IsianTeks
                    id="password_confirmation"
                    v-model="formulir.password_confirmation"
                    label="Ulangi password"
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
