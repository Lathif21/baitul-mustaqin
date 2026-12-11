<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { computed } from 'vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// SAN-06, D-63: daftar santri dalam wilayah pengguna, 50 per halaman, dengan filter "kedatangan
// sebelumnya belum diisi". Query string hanya berisi filter dan nomor halaman.
type BarisDaftar = {
    id: string;
    nomor: string | null;
    nama: string;
    kabkota: string | null;
    sebelumnya: number | null;
};

const props = defineProps<{
    daftar: {
        santri: BarisDaftar[];
        halaman: number;
        adaBerikutnya: boolean;
        belumDiisiSaja: boolean;
    };
}>();

function alamatHalaman(halaman: number, belumDiisiSaja: boolean): string {
    const query = new URLSearchParams();
    if (belumDiisiSaja) query.set('belum_diisi', 'true');
    if (halaman > 1) query.set('halaman', String(halaman));
    const teks = query.toString();
    return teks ? `/santri?${teks}` : '/santri';
}

const alamatFilter = computed(() => alamatHalaman(1, !props.daftar.belumDiisiSaja));
</script>

<template>
    <Head title="Daftar santri" />
    <LayoutUtama>
        <h1 class="text-2xl font-semibold">Daftar santri</h1>
        <Link :href="alamatFilter" class="underline">
            {{
                daftar.belumDiisiSaja
                    ? 'Tampilkan semua santri'
                    : 'Tampilkan yang kedatangan sebelumnya belum diisi'
            }}
        </Link>
        <p v-if="daftar.santri.length === 0">Tidak ada santri yang cocok di wilayah Anda.</p>
        <table v-else class="w-full text-left">
            <thead>
                <tr class="border-b">
                    <th class="py-2">Nomor santri</th>
                    <th>Nama</th>
                    <th>Kab/kota</th>
                    <th>Kedatangan sebelumnya</th>
                </tr>
            </thead>
            <tbody>
                <tr v-for="santri in daftar.santri" :key="santri.id" class="border-b">
                    <td class="py-2">{{ santri.nomor ?? '-' }}</td>
                    <td>
                        <Link :href="`/santri/${santri.id}`" class="underline">
                            {{ santri.nama }}
                        </Link>
                    </td>
                    <td>{{ santri.kabkota ?? '-' }}</td>
                    <td>{{ santri.sebelumnya ?? 'Belum diisi' }}</td>
                </tr>
            </tbody>
        </table>
        <nav aria-label="Halaman" class="flex gap-4">
            <Link
                v-if="daftar.halaman > 1"
                :href="alamatHalaman(daftar.halaman - 1, daftar.belumDiisiSaja)"
                class="underline"
            >
                Sebelumnya
            </Link>
            <span>Halaman {{ daftar.halaman }}</span>
            <Link
                v-if="daftar.adaBerikutnya"
                :href="alamatHalaman(daftar.halaman + 1, daftar.belumDiisiSaja)"
                class="underline"
            >
                Berikutnya
            </Link>
        </nav>
    </LayoutUtama>
</template>
