<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { formatTanggal } from '@baitul-mustaqin/ui';
import { computed } from 'vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// SAN-03, D-61: ringkasan baca-saja santri; profil lengkap menyusul di SAN-05.
type Domisili = {
    desa: string | null;
    kecamatan: string | null;
    kabkota: string;
    alamat: string | null;
    rt: string | null;
    rw: string | null;
};

const props = defineProps<{
    santri: {
        id: string;
        nomor: string | null;
        nama: string;
        jenisKelamin: 'L' | 'P';
        tempatLahir: string | null;
        tanggalLahir: string | null;
        statusNik: 'belum_diisi' | 'valid_lokal' | 'terverifikasi_dukcapil';
        adaFoto: boolean;
        domisili: Domisili | null;
    };
}>();

const LABEL_JENIS_KELAMIN = { L: 'Laki-laki', P: 'Perempuan' } as const;
const LABEL_STATUS_NIK = {
    belum_diisi: 'NIK perlu dilengkapi',
    valid_lokal: 'Valid (cek lokal)',
    terverifikasi_dukcapil: 'Terverifikasi Dukcapil',
} as const;

const lahir = computed(() => {
    const { tempatLahir, tanggalLahir } = props.santri;
    const tanggal = tanggalLahir ? formatTanggal(tanggalLahir) : null;
    return [tempatLahir, tanggal].filter(Boolean).join(', ') || '-';
});

const alamat = computed(() => {
    const d = props.santri.domisili;
    if (d === null) return '-';
    const rtRw = d.rt || d.rw ? `RT ${d.rt ?? '-'}/RW ${d.rw ?? '-'}` : null;
    return [d.alamat, rtRw, d.desa, d.kecamatan, d.kabkota].filter(Boolean).join(', ');
});
</script>

<template>
    <Head title="Ringkasan santri" />
    <LayoutUtama>
        <Link href="/santri/cari" class="underline">Kembali ke pencarian</Link>
        <div class="flex flex-wrap gap-6">
            <img
                v-if="santri.adaFoto"
                :src="`/santri/${santri.id}/foto`"
                alt="Foto santri"
                class="h-40 w-30 rounded border object-cover"
            />
            <div>
                <h1 class="text-2xl font-semibold">{{ santri.nama }}</h1>
                <dl class="mt-3 grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
                    <dt class="font-medium">Nomor santri</dt>
                    <dd>{{ santri.nomor ?? '-' }}</dd>
                    <dt class="font-medium">Jenis kelamin</dt>
                    <dd>{{ LABEL_JENIS_KELAMIN[santri.jenisKelamin] }}</dd>
                    <dt class="font-medium">Tempat, tanggal lahir</dt>
                    <dd>{{ lahir }}</dd>
                    <dt class="font-medium">Status NIK</dt>
                    <dd>{{ LABEL_STATUS_NIK[santri.statusNik] }}</dd>
                    <dt class="font-medium">Domisili</dt>
                    <dd>{{ alamat }}</dd>
                </dl>
            </div>
        </div>
    </LayoutUtama>
</template>
