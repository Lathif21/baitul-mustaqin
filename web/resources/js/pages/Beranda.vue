<script setup lang="ts">
import { Head, Link, router, useForm, usePage } from '@inertiajs/vue3';
import { formatHariTanggal } from '@baitul-mustaqin/ui';
import {
    BedDouble,
    CalendarPlus,
    ClipboardList,
    FileUp,
    IdCard,
    Search,
    TriangleAlert,
    UserPlus,
    Users,
} from 'lucide-vue-next';
import { computed } from 'vue';
import IsianTeks from '../components/IsianTeks.vue';
import PintasanBeranda from '../components/PintasanBeranda.vue';
import AktivitasTerakhir from '../features/beranda/AktivitasTerakhir.vue';
import GrafikPendaftaran from '../features/beranda/GrafikPendaftaran.vue';
import KartuAngka from '../features/beranda/KartuAngka.vue';
import PeringatanEnamMinggu from '../features/beranda/PeringatanEnamMinggu.vue';
import SantriBaruTerakhir from '../features/beranda/SantriBaruTerakhir.vue';
import SebaranWilayah from '../features/beranda/SebaranWilayah.vue';
import {
    type Aktivitas,
    type PeringatanEnamMinggu as BarisEnamMinggu,
    type Pondok,
    type RingkasanBeranda,
    formatAngka,
} from '../features/beranda/ringkasan';
import LayoutUtama from '../layouts/LayoutUtama.vue';
import type { PropsBersama } from '../lib/props-bersama';

// Beranda (D-66, D-68): sapaan, ringkasan santri dalam wilayah pengguna, cari cepat, dan pintasan.
// Aktivitas terakhir dan peringatan 6 minggu (KED-05) hanya dikirim untuk Admin.
defineProps<{
    ringkasan: RingkasanBeranda;
    pondok: Pondok;
    peringatanEnamMinggu: BarisEnamMinggu[] | null;
    aktivitas: Aktivitas[] | null;
}>();

const halaman = usePage<PropsBersama>();
const pengguna = computed(() => halaman.props.pengguna);
const perluDitinjau = computed(() => halaman.props.perluDitinjau ?? 0);
const hariIni = formatHariTanggal(new Date().toISOString());

// Cari cepat memakai pencarian santri yang sama (SAN-03): kata kunci lewat POST, tidak di URL.
const formulir = useForm({ kata: '', tanggal_lahir: '' });

function cari(): void {
    formulir.post('/santri/cari');
}

// Tahun grafik ada di URL (bukan data pribadi); hanya ringkasan yang dimuat ulang.
function pilihTahun(tahun: number): void {
    router.get('/', { tahun }, { preserveScroll: true, preserveState: true, only: ['ringkasan'] });
}
</script>

<template>
    <Head title="Beranda" />
    <LayoutUtama>
        <header class="space-y-1">
            <h1 class="judul-halaman">Assalamu'alaikum, {{ pengguna?.namaTampilan }}</h1>
            <p class="teks-redup">{{ hariIni }}</p>
        </header>

        <p v-if="perluDitinjau > 0" class="kotak-peringatan flex flex-wrap items-center gap-2">
            <TriangleAlert :size="20" aria-hidden="true" />
            {{ formatAngka(perluDitinjau) }} aksi dari pos ditolak dan perlu ditinjau.
            <Link href="/aksi-pos" class="tautan">Lihat aksi pos ditolak</Link>
        </p>

        <PeringatanEnamMinggu
            v-if="peringatanEnamMinggu && peringatanEnamMinggu.length > 0"
            :santri="peringatanEnamMinggu"
        />

        <p v-if="ringkasan.total === 0" class="kotak-info">
            Belum ada santri di wilayah Anda. Santri yang didaftarkan atau diimpor akan dihitung di
            sini.
        </p>
        <div v-else class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
            <KartuAngka
                judul="Total santri"
                :nilai="ringkasan.total"
                :keterangan="`Putra ${formatAngka(ringkasan.putra)} · Putri ${formatAngka(ringkasan.putri)}`"
                :ikon="Users"
            />
            <KartuAngka
                judul="Santri baru bulan ini"
                :nilai="ringkasan.bulanIni"
                :keterangan="`Bulan lalu ${formatAngka(ringkasan.bulanLalu)} santri baru`"
                :ikon="CalendarPlus"
            />
            <KartuAngka
                judul="Data belum lengkap"
                :nilai="ringkasan.belumLengkap"
                keterangan="Tanpa foto, tanpa NIK, atau kedatangan sebelumnya belum diisi."
                :ikon="TriangleAlert"
            >
                <Link href="/santri?belum_lengkap=true" class="tautan inline-block">
                    Lihat santri yang datanya belum lengkap
                </Link>
            </KartuAngka>
            <KartuAngka
                judul="Sedang di pondok"
                :nilai="pondok.sedangDiPondok"
                keterangan="Santri dengan kedatangan aktif."
                :ikon="BedDouble"
            />
            <KartuAngka
                judul="Izin aktif"
                :nilai="pondok.izinAktif"
                keterangan="Izin DPD yang belum dipakai dan belum kedaluwarsa."
                :ikon="IdCard"
            >
                <Link href="/izin?status=aktif" class="tautan inline-block">Lihat izin aktif</Link>
            </KartuAngka>
        </div>

        <section class="kartu space-y-4" aria-labelledby="judul-cari-cepat">
            <h2 id="judul-cari-cepat" class="judul-bagian">Cari santri</h2>
            <form class="flex flex-wrap items-start gap-4" novalidate @submit.prevent="cari">
                <div class="min-w-64 flex-1">
                    <IsianTeks
                        id="kata"
                        v-model="formulir.kata"
                        label="Nomor santri atau NIK"
                        :galat="formulir.errors.kata"
                    />
                </div>
                <button
                    type="submit"
                    class="tombol tombol-utama sm:mt-8"
                    :disabled="formulir.processing"
                >
                    <Search :size="20" aria-hidden="true" />
                    Cari
                </button>
            </form>
            <Link href="/santri/cari" class="tautan inline-block">
                Mencari dengan nama? Pakai nama dan tanggal lahir
            </Link>
        </section>

        <div v-if="ringkasan.total > 0" class="grid grid-cols-1 gap-4 xl:grid-cols-3">
            <div class="xl:col-span-2">
                <GrafikPendaftaran
                    :tahun="ringkasan.grafik.tahun"
                    :pilihan-tahun="ringkasan.grafik.pilihanTahun"
                    :per-bulan="ringkasan.grafik.perBulan"
                    @pilih-tahun="pilihTahun"
                />
            </div>
            <SebaranWilayah
                :tingkat="ringkasan.sebaran.tingkat"
                :wilayah="ringkasan.sebaran.wilayah"
            />
        </div>

        <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
            <SantriBaruTerakhir v-if="ringkasan.total > 0" :santri="ringkasan.santriBaru" />
            <AktivitasTerakhir v-if="aktivitas" :aktivitas="aktivitas" />
        </div>

        <section class="space-y-4" aria-labelledby="judul-pintasan">
            <h2 id="judul-pintasan" class="judul-bagian">Pintasan</h2>
            <div class="grid gap-4 sm:grid-cols-2 xl:grid-cols-3">
                <PintasanBeranda
                    href="/santri/baru"
                    judul="Pendaftaran santri baru"
                    keterangan="Isi data diri, domisili, foto, dan persetujuan."
                    :ikon="UserPlus"
                />
                <PintasanBeranda
                    href="/santri?belum_diisi=true"
                    judul="Lengkapi kedatangan sebelumnya"
                    keterangan="Santri yang jumlah kedatangan sebelumnya belum diisi."
                    :ikon="ClipboardList"
                />
                <PintasanBeranda
                    v-if="pengguna?.isAdmin"
                    href="/impor"
                    judul="Unggah file data lama"
                    keterangan="Baca file Excel santri 1998–2016."
                    :ikon="FileUp"
                />
            </div>
        </section>
    </LayoutUtama>
</template>
