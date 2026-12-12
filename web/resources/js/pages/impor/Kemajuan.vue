<script setup lang="ts">
import { Head, Link, router, usePoll } from '@inertiajs/vue3';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import { computed, watch } from 'vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';
import { type BatchImpor, labelStatusBatch, pesanAlasanImpor } from '../../lib/impor';

// IMP-01 s.d. IMP-06: kemajuan membaca file lalu menyimpannya ke data santri. Halaman memuat
// ulang sendiri selama job antrean masih berjalan.
const props = defineProps<{
    batch: BatchImpor;
    barisGagal: { nomorBaris: number; alasan: string }[];
    barisPerluCek: { nomorBaris: number; alasan: string[]; santriId: string }[];
}>();

const sedangBerjalan = computed(() => props.batch.sedangDibaca || props.batch.sedangDisimpan);
const { start, stop } = usePoll(2000, {}, { autoStart: sedangBerjalan.value });
watch(sedangBerjalan, (berjalan) => (berjalan ? start() : stop()));

const bisaDisimpan = computed(() => {
    const { status, sedangDibaca, sedangDisimpan, terbaca } = props.batch;
    return status === 'diproses' && !sedangDibaca && !sedangDisimpan && terbaca > 0;
});

function simpanKeDataSantri() {
    router.post(`/impor/${props.batch.id}/simpan`, {}, { preserveScroll: true });
}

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
            <dt class="teks-redup">Santri baru</dt>
            <dd>{{ batch.baru }}</dd>
            <dt class="teks-redup">Santri diperbarui</dt>
            <dd>{{ batch.diperbarui }}</dd>
            <dt class="teks-redup">Santri perlu dicek</dt>
            <dd>{{ batch.perluCek }}</dd>
            <!-- Dihitung dari data mentah, yang dihapus saat batch selesai disimpan (PRIV-05). -->
            <template v-if="batch.status === 'diproses'">
                <dt class="teks-redup">Tanggal lahir perlu dilengkapi</dt>
                <dd>{{ batch.tanggalLahirPerluDilengkapi }}</dd>
                <dt class="teks-redup">Kab/kota belum cocok</dt>
                <dd>
                    {{ batch.kabkotaBelumCocok }}
                    <Link v-if="batch.kabkotaBelumCocok > 0" href="/impor/kabkota" class="tautan">
                        Cocokkan kab/kota
                    </Link>
                </dd>
            </template>
        </dl>
        <p v-if="kemajuan" role="status">{{ kemajuan }}</p>
        <p v-if="batch.sedangDisimpan" role="status">
            Menyimpan ke data santri, {{ batch.terbaca }} baris tersisa…
        </p>
        <div v-if="bisaDisimpan" class="space-y-1">
            <button
                type="button"
                class="tombol tombol-utama"
                :disabled="batch.kabkotaBelumCocok > 0"
                @click="simpanKeDataSantri"
            >
                Simpan ke data santri
            </button>
            <p v-if="batch.kabkotaBelumCocok > 0" class="teks-redup">
                Cocokkan dulu semua kab/kota sebelum menyimpan.
            </p>
        </div>
        <p v-if="batch.alasanGagal" class="font-medium text-bahaya" role="alert">
            {{ pesanAlasanImpor(batch.alasanGagal) }}
        </p>
        <section v-if="barisPerluCek.length > 0" class="space-y-2">
            <h2 class="judul-bagian">Santri yang perlu dicek</h2>
            <div class="bingkai-tabel">
                <table class="tabel">
                    <thead>
                        <tr>
                            <th>Baris</th>
                            <th>Alasan</th>
                            <th>Santri</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="satu in barisPerluCek" :key="satu.nomorBaris" class="border-b">
                            <td>{{ satu.nomorBaris }}</td>
                            <td>{{ satu.alasan.map(pesanAlasanImpor).join(' ') }}</td>
                            <td>
                                <Link :href="`/santri/${satu.santriId}`" class="tautan">
                                    Lihat profil
                                </Link>
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </section>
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
