<script setup lang="ts">
// Scan masuk yang lolos aturan (KED-01): pilih kamar sejenis, lalu penitipan (TTP-01) atau tanpa
// titipan. Kedatangan baru tercatat saat "Simpan scan masuk", bersama penitipannya.
import { computed, ref } from 'vue';
import { IsianPilihan, type Pilihan } from '@baitul-mustaqin/ui';
import DaftarBarangTitipan, { type BarisBarang } from './DaftarBarangTitipan.vue';
import {
    catatScanMasuk,
    pesanDari,
    tambahJenisBarang,
    type HasilCatatMasuk,
    type PilihanMasuk,
    type RingkasanSantri,
} from '../lib/perintah';

const props = defineProps<{ santri: RingkasanSantri; pilihan: PilihanMasuk }>();
const emit = defineEmits<{ selesai: [hasil: HasilCatatMasuk]; batal: [] }>();

const kamarId = ref('');
const isTitip = ref(false);
const lokerId = ref(props.pilihan.saran_loker_id ?? '');
const barang = ref<BarisBarang[]>([{ jenis_barang_id: '', jumlah: 1, keterangan: '' }]);
const jenisBarang = ref(props.pilihan.jenis_barang);
const galat = ref('');
const sibuk = ref(false);

const pilihanKamar = computed<Pilihan[]>(() =>
    props.pilihan.kamar.map((kamar) => ({ kode: kamar.id, nama: kamar.nomor })),
);
const pilihanLoker = computed<Pilihan[]>(() =>
    props.pilihan.loker.map((loker) => ({
        kode: loker.id,
        nama: `${loker.kode} · ${loker.penitipan_aktif} titipan aktif`,
    })),
);
const kodeSaran = computed(
    () => props.pilihan.loker.find((loker) => loker.id === props.pilihan.saran_loker_id)?.kode,
);

async function tambahJenis(nama: string): Promise<void> {
    try {
        const jenis = await tambahJenisBarang(nama);
        if (!jenisBarang.value.some((ada) => ada.id === jenis.id)) jenisBarang.value.push(jenis);
    } catch (kesalahan) {
        galat.value = pesanDari(kesalahan, 'Jenis barang gagal ditambahkan.');
    }
}

function penitipan(): { loker_id: string; barang: BarisBarang[] } | null {
    if (!isTitip.value) return null;
    return { loker_id: lokerId.value, barang: barang.value };
}

async function simpan(): Promise<void> {
    if (sibuk.value) return;
    sibuk.value = true;
    galat.value = '';
    try {
        const permintaan = { santri_id: props.santri.id, kamar_id: kamarId.value };
        emit('selesai', await catatScanMasuk({ ...permintaan, penitipan: penitipan() }));
    } catch (kesalahan) {
        galat.value = pesanDari(kesalahan, 'Scan masuk gagal dicatat.');
    } finally {
        sibuk.value = false;
    }
}
</script>

<template>
    <form class="kartu flex flex-col gap-5" aria-label="Scan masuk" @submit.prevent="simpan">
        <IsianPilihan
            v-model="kamarId"
            label="Kamar"
            kosong="Pilih kamar"
            :pilihan="pilihanKamar"
        />
        <label class="flex items-center gap-2 font-semibold">
            <input v-model="isTitip" type="checkbox" class="size-5" />
            Titip barang
        </label>
        <template v-if="isTitip">
            <IsianPilihan
                v-model="lokerId"
                label="Loker"
                kosong="Pilih loker"
                :pilihan="pilihanLoker"
            />
            <p v-if="kodeSaran" class="teks-redup">Saran loker: {{ kodeSaran }}</p>
            <DaftarBarangTitipan
                v-model="barang"
                :jenis-barang="jenisBarang"
                @tambah-jenis="tambahJenis"
            />
        </template>
        <p v-if="galat" class="pesan-galat" role="alert">{{ galat }}</p>
        <div class="flex gap-3">
            <button type="submit" class="tombol tombol-utama" :disabled="sibuk || kamarId === ''">
                Simpan scan masuk
            </button>
            <button type="button" class="tombol tombol-garis" @click="emit('batal')">Batal</button>
        </div>
    </form>
</template>
