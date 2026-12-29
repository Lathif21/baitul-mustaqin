<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { formatTanggal } from '@baitul-mustaqin/ui';
import { computed } from 'vue';
import type { IzinSantri as Izin } from '../../features/izin/izin';
import IzinSantri from '../../features/izin/IzinSantri.vue';
import KedatanganSantri from '../../features/santri/KedatanganSantri.vue';
import type { Kedatangan } from '../../features/santri/kedatangan';
import RiwayatDomisili, { type BarisRiwayat } from '../../features/santri/RiwayatDomisili.vue';
import { teksDomisili, type Domisili } from '../../features/santri/teks-domisili';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// SAN-05, D-63: profil santri dengan data D-14, kedatangan, dan riwayat domisili, serta tautan
// pindah domisili dan koreksi alamat (SAN-04), pengisian kedatangan sebelumnya (SAN-06), dan izin
// (IZN-01, IZN-02), serta tautan kartu santri untuk Admin (KRT-01, OP-06).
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
        dataDiri: {
            nik: string | null;
            noHp: string | null;
            email: string | null;
            pekerjaan: string | null;
        };
        kedatangan: Kedatangan;
        domisili: Domisili | null;
        riwayatDomisili: BarisRiwayat[];
    };
    bolehUbahKedatangan: boolean;
    bolehCetakKartu: boolean;
    bolehUbahData: boolean;
    izin: Izin;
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

const alamat = computed(() => (props.santri.domisili ? teksDomisili(props.santri.domisili) : '-'));
const data = computed(() => props.santri.dataDiri);
</script>

<template>
    <Head title="Profil santri" />
    <LayoutUtama>
        <Link href="/santri" class="tautan">Kembali ke daftar santri</Link>
        <div class="kartu flex flex-wrap gap-6">
            <img
                v-if="santri.adaFoto"
                :src="`/santri/${santri.id}/foto`"
                alt="Foto santri"
                class="h-40 w-30 rounded border object-cover"
            />
            <div>
                <h1 class="judul-halaman">{{ santri.nama }}</h1>
                <dl class="mt-3 grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
                    <dt class="teks-redup">Nomor santri</dt>
                    <dd>{{ santri.nomor ?? '-' }}</dd>
                    <dt class="teks-redup">NIK</dt>
                    <dd>
                        {{ data.nik ?? '-' }} ({{ LABEL_STATUS_NIK[santri.statusNik] }})
                        <Link
                            v-if="santri.statusNik === 'belum_diisi'"
                            :href="`/santri/${santri.id}/nik`"
                            class="tautan"
                        >
                            Lengkapi NIK
                        </Link>
                    </dd>
                    <dt class="teks-redup">Jenis kelamin</dt>
                    <dd>{{ LABEL_JENIS_KELAMIN[santri.jenisKelamin] }}</dd>
                    <dt class="teks-redup">Tempat, tanggal lahir</dt>
                    <dd>{{ lahir }}</dd>
                    <dt class="teks-redup">Pekerjaan</dt>
                    <dd>{{ data.pekerjaan ?? '-' }}</dd>
                    <dt class="teks-redup">No. HP</dt>
                    <dd>{{ data.noHp ?? '-' }}</dd>
                    <dt class="teks-redup">Email</dt>
                    <dd>{{ data.email ?? '-' }}</dd>
                    <dt class="teks-redup">Domisili</dt>
                    <dd>{{ alamat }}</dd>
                </dl>
                <nav aria-label="Ubah domisili" class="mt-3 flex gap-4">
                    <Link
                        :href="`/santri/${santri.id}/domisili/pindah`"
                        class="tombol tombol-garis tombol-kecil"
                    >
                        Pindah domisili
                    </Link>
                    <Link
                        :href="`/santri/${santri.id}/domisili/koreksi`"
                        class="tombol tombol-garis tombol-kecil"
                    >
                        Koreksi alamat
                    </Link>
                    <Link
                        v-if="bolehUbahData"
                        :href="`/santri/${santri.id}/ubah`"
                        class="tombol tombol-garis tombol-kecil"
                    >
                        Ubah data
                    </Link>
                    <Link
                        v-if="bolehUbahData"
                        :href="`/santri/${santri.id}/hapus`"
                        class="tombol tombol-garis tombol-kecil"
                    >
                        Hapus data pribadi
                    </Link>
                    <Link
                        v-if="bolehCetakKartu"
                        :href="`/santri/${santri.id}/kartu`"
                        class="tombol tombol-garis tombol-kecil"
                    >
                        Kartu santri
                    </Link>
                </nav>
            </div>
        </div>
        <IzinSantri :santri-id="santri.id" :izin="izin" />
        <KedatanganSantri
            :santri-id="santri.id"
            :kedatangan="santri.kedatangan"
            :boleh-ubah="bolehUbahKedatangan"
        />
        <RiwayatDomisili
            v-if="santri.riwayatDomisili.length > 0"
            :riwayat="santri.riwayatDomisili"
        />
    </LayoutUtama>
</template>
