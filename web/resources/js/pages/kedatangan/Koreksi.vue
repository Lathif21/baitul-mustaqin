<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import { formatTanggalWaktu, tanggalJamWib } from '@baitul-mustaqin/ui';
import IsianWaktuWib from '../../features/santri/IsianWaktuWib.vue';
import RiwayatKoreksi from '../../features/santri/RiwayatKoreksi.vue';
import type { KedatanganDikoreksi, Koreksi } from '../../features/santri/kedatangan';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// KED-04, D-85: Admin mengoreksi waktu masuk dan keluar kedatangan dengan alasan wajib. Waktu
// keluar kedatangan aktif dicatat lewat scan keluar di pos, jadi isiannya tidak ditampilkan.
const props = defineProps<{ kedatangan: KedatanganDikoreksi; koreksi: Koreksi[] }>();

function isianAwal(waktu: string | null): string {
    if (waktu === null) return '';
    const { tanggal, jam } = tanggalJamWib(waktu);
    return `${tanggal}T${jam}`;
}

const formulir = useForm({
    waktu_masuk: isianAwal(props.kedatangan.waktuMasuk),
    waktu_keluar: isianAwal(props.kedatangan.waktuKeluar),
    alasan: '',
});
const profil = `/santri/${props.kedatangan.santri.id}`;

function simpan(): void {
    formulir.post(`/kedatangan/${props.kedatangan.id}/koreksi`);
}
</script>

<template>
    <Head title="Koreksi kedatangan" />
    <LayoutUtama>
        <div class="max-w-2xl space-y-6">
            <h1 class="judul-halaman">Koreksi kedatangan</h1>
            <p>
                {{ kedatangan.santri.nama }} ({{ kedatangan.santri.nomor ?? 'tanpa nomor' }}), masuk
                {{ formatTanggalWaktu(kedatangan.waktuMasuk) }}.
            </p>
            <form class="space-y-4" novalidate @submit.prevent="simpan">
                <IsianWaktuWib
                    v-model="formulir.waktu_masuk"
                    label="Waktu masuk"
                    :galat="formulir.errors.waktu_masuk"
                />
                <IsianWaktuWib
                    v-if="kedatangan.waktuKeluar"
                    v-model="formulir.waktu_keluar"
                    label="Waktu keluar"
                    :galat="formulir.errors.waktu_keluar"
                />
                <p v-else class="kotak-info">
                    Santri masih di pondok; waktu keluar dicatat lewat scan keluar di pos.
                </p>
                <div>
                    <label for="alasan" class="label-isian">Alasan koreksi</label>
                    <textarea
                        id="alasan"
                        v-model="formulir.alasan"
                        rows="3"
                        maxlength="500"
                        class="isian mt-1 w-full"
                        :aria-invalid="formulir.errors.alasan ? 'true' : undefined"
                        aria-describedby="alasan-galat"
                    ></textarea>
                    <p v-if="formulir.errors.alasan" id="alasan-galat" class="pesan-galat">
                        {{ formulir.errors.alasan }}
                    </p>
                </div>
                <div class="flex items-center gap-4">
                    <button
                        type="submit"
                        class="tombol tombol-utama"
                        :disabled="formulir.processing"
                    >
                        Simpan koreksi
                    </button>
                    <Link :href="profil" class="tautan">Batal</Link>
                </div>
            </form>
            <RiwayatKoreksi v-if="koreksi.length > 0" :koreksi="koreksi" />
        </div>
    </LayoutUtama>
</template>
