<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import {
    type AksiPos,
    type StatusTinjauan,
    labelJenisAksi,
} from '../../features/aksi-pos/aksi-pos';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// OFF-02, D-83: aksi pos yang ditolak server. Admin melihat semua dan menandainya sudah ditinjau;
// DPD hanya melihat aksi santri wilayahnya. Query string hanya berisi status dan halaman. Prop
// `tab` (bukan `status`) agar tidak menimpa pesan kilat bersama.
const props = defineProps<{
    aksi: AksiPos[];
    tab: StatusTinjauan;
    halaman: number;
    adaBerikutnya: boolean;
    bolehMeninjau: boolean;
}>();

const TAB: { status: StatusTinjauan; label: string }[] = [
    { status: 'ditolak', label: 'Perlu ditinjau' },
    { status: 'ditinjau', label: 'Sudah ditinjau' },
];

function alamat(status: StatusTinjauan, halaman: number): string {
    const query = new URLSearchParams();
    if (status === 'ditinjau') query.set('status', status);
    if (halaman > 1) query.set('halaman', String(halaman));
    const teks = query.toString();
    return teks ? `/aksi-pos?${teks}` : '/aksi-pos';
}

function kosong(): string {
    return props.tab === 'ditolak'
        ? 'Tidak ada aksi pos yang perlu ditinjau.'
        : 'Belum ada aksi pos yang sudah ditinjau.';
}
</script>

<template>
    <Head title="Aksi pos ditolak" />
    <LayoutUtama>
        <header class="space-y-1">
            <h1 class="judul-halaman">Aksi pos ditolak</h1>
            <p class="teks-redup">
                Aksi dari aplikasi pos yang ditolak server. Data di pos sudah disamakan lagi dengan
                server; tinjau apa yang terjadi di lapangan.
            </p>
        </header>
        <nav aria-label="Status tinjauan" class="flex flex-wrap gap-2">
            <Link
                v-for="pilihan in TAB"
                :key="pilihan.status"
                :href="alamat(pilihan.status, 1)"
                :aria-current="pilihan.status === props.tab ? 'true' : undefined"
                class="tombol tombol-kecil"
                :class="pilihan.status === props.tab ? 'tombol-utama' : 'tombol-garis'"
            >
                {{ pilihan.label }}
            </Link>
        </nav>
        <p v-if="aksi.length === 0">{{ kosong() }}</p>
        <div v-else class="bingkai-tabel">
            <table class="tabel">
                <thead>
                    <tr>
                        <th>Waktu kejadian</th>
                        <th>Aksi</th>
                        <th>Alasan ditolak</th>
                        <th>Santri</th>
                        <th>{{ props.tab === 'ditolak' ? 'Perangkat' : 'Tinjauan' }}</th>
                        <th v-if="bolehMeninjau && props.tab === 'ditolak'">
                            <span class="sr-only">Tinjau</span>
                        </th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="satu in aksi" :key="satu.id">
                        <td class="whitespace-nowrap">{{ formatTanggalWaktu(satu.terjadiAt) }}</td>
                        <td>{{ labelJenisAksi(satu.jenis) }}</td>
                        <td>{{ satu.alasan }}</td>
                        <td>
                            <template v-if="satu.santri">
                                <Link :href="`/santri/${satu.santri.id}`" class="tautan">
                                    {{ satu.santri.nama }}
                                </Link>
                                <span class="block teks-redup text-base">
                                    {{ satu.santri.nomor ?? '-' }}
                                </span>
                            </template>
                            <span v-else>-</span>
                        </td>
                        <td v-if="satu.tinjauan">
                            {{ satu.tinjauan.catatan }}
                            <span class="block teks-redup text-base">
                                {{ satu.tinjauan.oleh ?? '-' }},
                                {{ formatTanggalWaktu(satu.tinjauan.waktu) }}
                            </span>
                        </td>
                        <td v-else>
                            {{ satu.perangkat }}
                            <span class="block teks-redup text-base">{{
                                satu.adminPos ?? '-'
                            }}</span>
                        </td>
                        <td v-if="bolehMeninjau && props.tab === 'ditolak'">
                            <Link
                                :href="`/aksi-pos/${satu.id}/tinjau`"
                                class="tombol tombol-kecil tombol-garis"
                            >
                                Tinjau
                            </Link>
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>
        <nav aria-label="Halaman" class="flex gap-4">
            <Link v-if="halaman > 1" :href="alamat(props.tab, halaman - 1)" class="tautan">
                Sebelumnya
            </Link>
            <span>Halaman {{ halaman }}</span>
            <Link v-if="adaBerikutnya" :href="alamat(props.tab, halaman + 1)" class="tautan">
                Berikutnya
            </Link>
        </nav>
    </LayoutUtama>
</template>
