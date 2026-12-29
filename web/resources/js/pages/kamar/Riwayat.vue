<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { IsianTanggal, formatTanggalWaktu } from '@baitul-mustaqin/ui';
import { computed, reactive } from 'vue';
import type { ModeRiwayat, PenghuniKamar, PilihanRiwayat } from '../../features/kamar/riwayat';
import IsianWaktuWib from '../../features/santri/IsianWaktuWib.vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// KMR-02: siapa yang menempati kamar pada waktu tertentu, atau selama rentang tanggal WIB.
const props = defineProps<{
    kamar: { id: string; nomor: string };
    pilihan: PilihanRiwayat;
    penghuni: PenghuniKamar[];
    galat: string | null;
}>();

const isian = reactive({
    mode: props.pilihan.mode as ModeRiwayat,
    waktu: props.pilihan.waktu ?? '',
    dari: props.pilihan.dari ?? '',
    sampai: props.pilihan.sampai ?? '',
});

// LAP-04: unduh hasil yang sedang tampil, dengan pilihan yang sudah dibaca server.
const tautanUnduh = computed(() => {
    const { mode, waktu, dari, sampai } = props.pilihan;
    const isian: Record<string, string> =
        mode === 'waktu'
            ? { mode, waktu: waktu ?? '' }
            : { mode, dari: dari ?? '', sampai: sampai ?? '' };
    return `/kamar/${props.kamar.id}/riwayat/ekspor?${new URLSearchParams(isian).toString()}`;
});

function tampilkan(): void {
    const query =
        isian.mode === 'waktu'
            ? { mode: 'waktu', waktu: isian.waktu }
            : { mode: 'rentang', dari: isian.dari, sampai: isian.sampai };
    router.get(`/kamar/${props.kamar.id}/riwayat`, query, { preserveState: true });
}
</script>

<template>
    <Head :title="`Riwayat kamar ${kamar.nomor}`" />
    <LayoutUtama>
        <div class="flex items-center justify-between">
            <h1 class="judul-halaman">Riwayat penghuni kamar {{ kamar.nomor }}</h1>
            <Link href="/kamar" class="tautan">Kembali ke daftar kamar</Link>
        </div>
        <form class="space-y-4" @submit.prevent="tampilkan">
            <fieldset class="flex gap-4">
                <legend class="label-isian">Tampilkan penghuni</legend>
                <label
                    ><input v-model="isian.mode" type="radio" value="waktu" /> Waktu tertentu</label
                >
                <label
                    ><input v-model="isian.mode" type="radio" value="rentang" /> Rentang
                    tanggal</label
                >
            </fieldset>
            <IsianWaktuWib v-if="isian.mode === 'waktu'" v-model="isian.waktu" label="Waktu" />
            <div v-else class="flex flex-wrap items-end gap-3">
                <IsianTanggal v-model="isian.dari" label="Dari tanggal" />
                <IsianTanggal v-model="isian.sampai" label="Sampai tanggal" />
            </div>
            <p v-if="galat" class="pesan-galat" role="alert">{{ galat }}</p>
            <div class="flex flex-wrap gap-3">
                <button type="submit" class="tombol tombol-utama">Tampilkan</button>
                <a v-if="!galat" :href="tautanUnduh" class="tombol">Unduh Excel</a>
            </div>
        </form>
        <p v-if="penghuni.length === 0 && !galat" class="teks-redup">
            Tidak ada penghuni pada waktu itu.
        </p>
        <div v-else-if="penghuni.length > 0" class="bingkai-tabel">
            <table class="tabel">
                <thead>
                    <tr>
                        <th>Nomor santri</th>
                        <th>Nama</th>
                        <th>Kab/kota</th>
                        <th>Masuk</th>
                        <th>Keluar</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="satu in penghuni" :key="satu.kedatanganId" class="border-b">
                        <td>{{ satu.nomor ?? '–' }}</td>
                        <td>
                            <Link :href="`/santri/${satu.santriId}`" class="tautan">{{
                                satu.nama
                            }}</Link>
                        </td>
                        <td>{{ satu.kabkota }}</td>
                        <td>{{ formatTanggalWaktu(satu.waktuMasuk) }}</td>
                        <td>
                            {{
                                satu.waktuKeluar
                                    ? formatTanggalWaktu(satu.waktuKeluar)
                                    : 'Masih di pondok'
                            }}
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>
    </LayoutUtama>
</template>
