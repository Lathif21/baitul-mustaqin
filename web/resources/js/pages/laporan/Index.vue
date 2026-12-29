<script setup lang="ts">
import { Head, Link, usePage } from '@inertiajs/vue3';
import type { Pilihan } from '@baitul-mustaqin/ui';
import { computed, reactive, ref } from 'vue';
import PilihKabkota from '../../features/laporan/PilihKabkota.vue';
import PilihPeriode from '../../features/laporan/PilihPeriode.vue';
import { type IsianPeriode, queryPeriode, tautan } from '../../features/laporan/periode';
import LayoutUtama from '../../layouts/LayoutUtama.vue';
import type { PropsBersama } from '../../lib/props-bersama';

// LAP-01 s.d. LAP-04 (D-88): unduh laporan Excel. DPD hanya Laporan Daerah untuk kab/kotanya.
const props = defineProps<{ kabkota: Pilihan[]; kabkotaTetap: boolean; hariIni: string }>();
const halaman = usePage<PropsBersama>();
const isAdmin = computed(() => halaman.props.pengguna?.isAdmin ?? false);

const [tahun = 2026, bulan = 1] = props.hariIni.split('-').map(Number);
const periode = reactive<IsianPeriode>({ jenis: 'bulanan', tanggal: props.hariIni, bulan, tahun });
const terpilih = ref<string[]>(props.kabkotaTetap ? props.kabkota.map((satu) => satu.kode) : []);
const daerahDenganPeriode = ref(false);
const penitipanDenganPeriode = ref(true);

const unduhPusat = computed(() => tautan('/laporan/pusat', queryPeriode(periode)));
const unduhDaerah = computed(() => {
    const query = {
        kabkota: terpilih.value.join(','),
        ...(daerahDenganPeriode.value ? queryPeriode(periode) : {}),
    };
    return tautan('/laporan/daerah', query);
});
const unduhPenitipan = computed(() =>
    tautan('/laporan/penitipan', penitipanDenganPeriode.value ? queryPeriode(periode) : {}),
);
</script>

<template>
    <Head title="Laporan" />
    <LayoutUtama>
        <h1 class="judul-halaman">Laporan</h1>
        <section class="kartu space-y-3">
            <PilihPeriode v-model="periode" />
        </section>
        <section v-if="isAdmin" class="kartu space-y-2">
            <h2 class="judul-bagian">Laporan Pusat</h2>
            <p class="teks-redup">Rekap per kab/kota dan daftar santri yang masuk dalam periode.</p>
            <a :href="unduhPusat" class="tombol tombol-utama">Unduh Laporan Pusat</a>
        </section>
        <section class="kartu space-y-3">
            <h2 class="judul-bagian">Laporan Daerah</h2>
            <p v-if="kabkotaTetap" class="teks-redup">
                Kab/kota: {{ kabkota.map((satu) => satu.nama).join(', ') }}
            </p>
            <PilihKabkota v-else v-model="terpilih" :pilihan="kabkota" />
            <label class="flex items-center gap-2">
                <input v-model="daerahDenganPeriode" type="checkbox" />
                Hanya santri yang masuk dalam periode
            </label>
            <a v-if="terpilih.length > 0" :href="unduhDaerah" class="tombol tombol-utama">
                Unduh Laporan Daerah
            </a>
        </section>
        <section v-if="isAdmin" class="kartu space-y-3">
            <h2 class="judul-bagian">Laporan Penitipan</h2>
            <label class="flex items-center gap-2">
                <input v-model="penitipanDenganPeriode" type="checkbox" />
                Sertakan riwayat penitipan dalam periode
            </label>
            <a :href="unduhPenitipan" class="tombol tombol-utama">Unduh Laporan Penitipan</a>
        </section>
        <section v-if="isAdmin" class="kartu space-y-2">
            <h2 class="judul-bagian">Riwayat Kamar</h2>
            <p class="teks-redup">
                Unduh dari halaman riwayat tiap kamar, dengan waktu atau rentang yang sama.
                <Link href="/kamar" class="tautan">Buka daftar kamar</Link>
            </p>
        </section>
    </LayoutUtama>
</template>
