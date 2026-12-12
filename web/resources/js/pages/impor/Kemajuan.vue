<script setup lang="ts">
import { Head, Link, usePoll } from '@inertiajs/vue3';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import { computed, watch } from 'vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';
import { type BatchImpor, labelStatusBatch, pesanAlasanImpor } from '../../lib/impor';

// IMP-01: kemajuan membaca file. Halaman memuat ulang sendiri selama file masih dibaca.
const props = defineProps<{
    batch: BatchImpor;
    barisGagal: { nomorBaris: number; alasan: string }[];
}>();

const { stop } = usePoll(2000, {}, { autoStart: props.batch.sedangDibaca });
watch(
    () => props.batch.sedangDibaca,
    (sedangDibaca) => {
        if (!sedangDibaca) stop();
    },
);

const kemajuan = computed(() => {
    const { jumlahBaris, barisDibaca, sedangDibaca } = props.batch;
    if (jumlahBaris === null) return sedangDibaca ? 'Menunggu giliran dibaca…' : null;
    // Baris kosong tidak disimpan, jadi hitungan dibaca bisa berhenti di bawah jumlah baris.
    if (!sedangDibaca) return `Selesai membaca ${jumlahBaris} baris`;
    return `Membaca baris ${barisDibaca} dari ${jumlahBaris}`;
});
</script>

<template>
    <Head title="Kemajuan impor" />
    <LayoutUtama>
        <Link href="/impor" class="tautan">Kembali ke impor data lama</Link>
        <h1 class="judul-halaman">Kemajuan impor</h1>
        <dl class="grid grid-cols-[max-content_1fr] gap-x-6 gap-y-1">
            <dt class="teks-redup">File</dt>
            <dd>{{ batch.namaFile }}</dd>
            <dt class="teks-redup">Diunggah</dt>
            <dd>{{ formatTanggalWaktu(batch.dibuat) }}</dd>
            <dt class="teks-redup">Status</dt>
            <dd>{{ labelStatusBatch[batch.status] }}</dd>
            <dt class="teks-redup">Baris terbaca</dt>
            <dd>{{ batch.terbaca }}</dd>
            <dt class="teks-redup">Baris gagal dibaca</dt>
            <dd>{{ batch.gagal }}</dd>
            <dt class="teks-redup">Tanggal lahir perlu dilengkapi</dt>
            <dd>{{ batch.tanggalLahirPerluDilengkapi }}</dd>
            <dt class="teks-redup">Kab/kota belum cocok</dt>
            <dd>
                {{ batch.kabkotaBelumCocok }}
                <Link v-if="batch.kabkotaBelumCocok > 0" href="/impor/kabkota" class="tautan">
                    Cocokkan kab/kota
                </Link>
            </dd>
        </dl>
        <p v-if="kemajuan" role="status">{{ kemajuan }}</p>
        <p v-if="batch.alasanGagal" class="font-medium text-bahaya" role="alert">
            {{ pesanAlasanImpor(batch.alasanGagal) }}
        </p>
        <section v-if="barisGagal.length > 0" class="space-y-2">
            <h2 class="judul-bagian">Baris yang gagal dibaca</h2>
            <div class="bingkai-tabel">
                <table class="tabel">
                    <thead>
                        <tr>
                            <th>Baris</th>
                            <th>Alasan</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="satu in barisGagal" :key="satu.nomorBaris" class="border-b">
                            <td>{{ satu.nomorBaris }}</td>
                            <td>{{ pesanAlasanImpor(satu.alasan) }}</td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </section>
    </LayoutUtama>
</template>
