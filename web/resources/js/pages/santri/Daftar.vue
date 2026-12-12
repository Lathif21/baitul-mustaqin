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
        <h1 class="judul-halaman">Daftar santri</h1>
        <Link :href="alamatFilter" class="tautan inline-block">
            {{
                daftar.belumDiisiSaja
                    ? 'Tampilkan semua santri'
                    : 'Tampilkan yang kedatangan sebelumnya belum diisi'
            }}
        </Link>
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
                :href="alamatHalaman(daftar.halaman - 1, daftar.belumDiisiSaja)"
                class="tautan"
            >
                Sebelumnya
            </Link>
            <span>Halaman {{ daftar.halaman }}</span>
            <Link
                v-if="daftar.adaBerikutnya"
                :href="alamatHalaman(daftar.halaman + 1, daftar.belumDiisiSaja)"
                class="tautan"
            >
                Berikutnya
            </Link>
        </nav>
    </LayoutUtama>
</template>
