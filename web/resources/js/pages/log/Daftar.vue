<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { reactive } from 'vue';
import { formatWaktuWib } from '../../lib/waktu';

interface BarisLog {
    waktu: string;
    pelaku: string | null;
    aksi: string;
    entitas: string | null;
    usernameEntitas: string | null;
    alasan: string | null;
    sumber: 'web' | 'pos';
}

interface Filter {
    pengguna: string | null;
    aksi: string | null;
    dari: string | null;
    sampai: string | null;
    halaman: number;
}

const props = defineProps<{
    baris: BarisLog[];
    adaBerikutnya: boolean;
    filter: Filter;
    akun: { id: string; username: string }[];
    kodeAksi: string[];
}>();

const labelAksi: Record<string, string> = {
    login_berhasil: 'Login berhasil',
    login_gagal: 'Login gagal',
    akun_dibuat: 'Akun dibuat',
    akun_dinonaktifkan: 'Akun dinonaktifkan',
    akun_diaktifkan: 'Akun diaktifkan',
    password_direset: 'Password direset',
};

const labelAlasan: Record<string, string> = {
    kredensial_salah: 'Username atau password salah',
    akun_terkunci: 'Akun terkunci',
};

const isian = reactive({
    pengguna: props.filter.pengguna ?? '',
    aksi: props.filter.aksi ?? '',
    dari: props.filter.dari ?? '',
    sampai: props.filter.sampai ?? '',
});

function buka(halaman: number): void {
    const query = Object.fromEntries(Object.entries(isian).filter(([, nilai]) => nilai !== ''));
    router.get('/log', { ...query, halaman }, { preserveState: true });
}

function objek(satu: BarisLog): string {
    if (satu.entitas === null) return '–';
    return satu.usernameEntitas ?? satu.entitas;
}
</script>

<template>
    <Head title="Log aktivitas" />
    <main class="mx-auto max-w-5xl space-y-4 p-8">
        <h1 class="text-2xl font-semibold">Log aktivitas</h1>
        <form class="flex flex-wrap items-end gap-3" @submit.prevent="buka(1)">
            <label class="flex flex-col text-sm"
                >Pengguna
                <select v-model="isian.pengguna" class="rounded border px-2 py-1">
                    <option value="">Semua</option>
                    <option v-for="satu in akun" :key="satu.id" :value="satu.id">
                        {{ satu.username }}
                    </option>
                </select>
            </label>
            <label class="flex flex-col text-sm"
                >Aksi
                <select v-model="isian.aksi" class="rounded border px-2 py-1">
                    <option value="">Semua</option>
                    <option v-for="kode in kodeAksi" :key="kode" :value="kode">
                        {{ labelAksi[kode] ?? kode }}
                    </option>
                </select>
            </label>
            <label class="flex flex-col text-sm"
                >Dari tanggal
                <input v-model="isian.dari" type="date" class="rounded border px-2 py-1" />
            </label>
            <label class="flex flex-col text-sm"
                >Sampai tanggal
                <input v-model="isian.sampai" type="date" class="rounded border px-2 py-1" />
            </label>
            <button type="submit" class="rounded bg-teal-700 px-4 py-2 text-white">Terapkan</button>
        </form>
        <table class="w-full text-left">
            <thead>
                <tr class="border-b">
                    <th class="py-2">Waktu</th>
                    <th>Pelaku</th>
                    <th>Aksi</th>
                    <th>Akun/objek</th>
                    <th>Alasan</th>
                    <th>Sumber</th>
                </tr>
            </thead>
            <tbody>
                <tr v-for="(satu, urutan) in baris" :key="urutan" class="border-b">
                    <td class="py-2">{{ formatWaktuWib(satu.waktu) }}</td>
                    <td>{{ satu.pelaku ?? '–' }}</td>
                    <td>{{ labelAksi[satu.aksi] ?? satu.aksi }}</td>
                    <td>{{ objek(satu) }}</td>
                    <td>
                        {{ satu.alasan === null ? '–' : (labelAlasan[satu.alasan] ?? satu.alasan) }}
                    </td>
                    <td>{{ satu.sumber === 'web' ? 'Web' : 'Pos' }}</td>
                </tr>
                <tr v-if="baris.length === 0">
                    <td colspan="6" class="py-4 text-gray-600">Tidak ada entri log.</td>
                </tr>
            </tbody>
        </table>
        <nav class="flex gap-4">
            <button
                v-if="filter.halaman > 1"
                type="button"
                class="underline"
                @click="buka(filter.halaman - 1)"
            >
                Sebelumnya
            </button>
            <button
                v-if="adaBerikutnya"
                type="button"
                class="underline"
                @click="buka(filter.halaman + 1)"
            >
                Berikutnya
            </button>
        </nav>
        <Link href="/" class="underline">Kembali ke beranda</Link>
    </main>
</template>
