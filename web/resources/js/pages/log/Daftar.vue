<script setup lang="ts">
import { Head, router } from '@inertiajs/vue3';
import { IsianTanggal, formatTanggalWaktu } from '@baitul-mustaqin/ui';
import { reactive } from 'vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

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
    santri_dibuat: 'Santri didaftarkan',
    domisili_dipindah: 'Domisili dipindah',
    alamat_dikoreksi: 'Alamat dikoreksi',
    kedatangan_sebelumnya_diubah: 'Kedatangan sebelumnya diubah',
    impor_dimulai: 'Impor data lama dimulai',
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
    <LayoutUtama>
        <h1 class="judul-halaman">Log aktivitas</h1>
        <form class="flex flex-wrap items-end gap-3" @submit.prevent="buka(1)">
            <label class="flex flex-col gap-1 font-semibold"
                >Pengguna
                <select v-model="isian.pengguna" class="isian">
                    <option value="">Semua</option>
                    <option v-for="satu in akun" :key="satu.id" :value="satu.id">
                        {{ satu.username }}
                    </option>
                </select>
            </label>
            <label class="flex flex-col gap-1 font-semibold"
                >Aksi
                <select v-model="isian.aksi" class="isian">
                    <option value="">Semua</option>
                    <option v-for="kode in kodeAksi" :key="kode" :value="kode">
                        {{ labelAksi[kode] ?? kode }}
                    </option>
                </select>
            </label>
            <IsianTanggal v-model="isian.dari" label="Dari tanggal" />
            <IsianTanggal v-model="isian.sampai" label="Sampai tanggal" />
            <button type="submit" class="tombol tombol-utama">Terapkan</button>
        </form>
        <div class="bingkai-tabel">
            <table class="tabel">
                <thead>
                    <tr>
                        <th>Waktu</th>
                        <th>Pelaku</th>
                        <th>Aksi</th>
                        <th>Akun/objek</th>
                        <th>Alasan</th>
                        <th>Sumber</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="(satu, urutan) in baris" :key="urutan" class="border-b">
                        <td>{{ formatTanggalWaktu(satu.waktu) }}</td>
                        <td>{{ satu.pelaku ?? '–' }}</td>
                        <td>{{ labelAksi[satu.aksi] ?? satu.aksi }}</td>
                        <td>{{ objek(satu) }}</td>
                        <td>
                            {{
                                satu.alasan === null
                                    ? '–'
                                    : (labelAlasan[satu.alasan] ?? satu.alasan)
                            }}
                        </td>
                        <td>{{ satu.sumber === 'web' ? 'Web' : 'Pos' }}</td>
                    </tr>
                    <tr v-if="baris.length === 0">
                        <td colspan="6" class="teks-redup">Tidak ada entri log.</td>
                    </tr>
                </tbody>
            </table>
        </div>
        <nav class="flex gap-4">
            <button
                v-if="filter.halaman > 1"
                type="button"
                class="tautan"
                @click="buka(filter.halaman - 1)"
            >
                Sebelumnya
            </button>
            <button
                v-if="adaBerikutnya"
                type="button"
                class="tautan"
                @click="buka(filter.halaman + 1)"
            >
                Berikutnya
            </button>
        </nav>
    </LayoutUtama>
</template>
