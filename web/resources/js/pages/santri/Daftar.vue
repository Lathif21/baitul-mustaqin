<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// SAN-06, D-63, D-68: daftar santri dalam wilayah pengguna, 50 per halaman, dengan saringan
// "kedatangan sebelumnya belum diisi" dan "data belum lengkap". Query string hanya berisi
// saringan dan nomor halaman.
type BarisDaftar = {
    id: string;
    nomor: string | null;
    nama: string;
    kabkota: string | null;
    sebelumnya: number | null;
};

type Saringan = 'semua' | 'belum_diisi' | 'belum_lengkap';

defineProps<{
    daftar: {
        santri: BarisDaftar[];
        halaman: number;
        adaBerikutnya: boolean;
        saringan: Saringan;
    };
}>();

const PILIHAN_SARINGAN: { saringan: Saringan; label: string }[] = [
    { saringan: 'semua', label: 'Semua santri' },
    { saringan: 'belum_diisi', label: 'Kedatangan belum diisi' },
    { saringan: 'belum_lengkap', label: 'Data belum lengkap' },
];

function alamatHalaman(halaman: number, saringan: Saringan): string {
    const query = new URLSearchParams();
    if (saringan !== 'semua') query.set(saringan, 'true');
    if (halaman > 1) query.set('halaman', String(halaman));
    const teks = query.toString();
    return teks ? `/santri?${teks}` : '/santri';
}
</script>

<template>
    <Head title="Daftar santri" />
    <LayoutUtama>
        <h1 class="judul-halaman">Daftar santri</h1>
        <nav aria-label="Saringan daftar" class="flex flex-wrap gap-2">
            <Link
                v-for="pilihan in PILIHAN_SARINGAN"
                :key="pilihan.saringan"
                :href="alamatHalaman(1, pilihan.saringan)"
                :aria-current="pilihan.saringan === daftar.saringan ? 'true' : undefined"
                class="tombol tombol-kecil"
                :class="pilihan.saringan === daftar.saringan ? 'tombol-utama' : 'tombol-garis'"
            >
                {{ pilihan.label }}
            </Link>
        </nav>
        <p v-if="daftar.santri.length === 0">Tidak ada santri yang cocok di wilayah Anda.</p>
        <div v-else class="bingkai-tabel">
            <table class="tabel">
                <thead>
                    <tr>
                        <th>Nomor santri</th>
                        <th>Nama</th>
                        <th>Kab/kota</th>
                        <th>Kedatangan sebelumnya</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="santri in daftar.santri" :key="santri.id" class="border-b">
                        <td>{{ santri.nomor ?? '-' }}</td>
                        <td>
                            <Link :href="`/santri/${santri.id}`" class="tautan">
                                {{ santri.nama }}
                            </Link>
                        </td>
                        <td>{{ santri.kabkota ?? '-' }}</td>
                        <td>
                            <span
                                v-if="santri.sebelumnya === null"
                                class="label-status label-perhatian"
                                >Belum diisi</span
                            >
                            <template v-else>{{ santri.sebelumnya }}</template>
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>
        <nav aria-label="Halaman" class="flex gap-4">
            <Link
                v-if="daftar.halaman > 1"
                :href="alamatHalaman(daftar.halaman - 1, daftar.saringan)"
                class="tautan"
            >
                Sebelumnya
            </Link>
            <span>Halaman {{ daftar.halaman }}</span>
            <Link
                v-if="daftar.adaBerikutnya"
                :href="alamatHalaman(daftar.halaman + 1, daftar.saringan)"
                class="tautan"
            >
                Berikutnya
            </Link>
        </nav>
    </LayoutUtama>
</template>
