<script setup lang="ts">
// Daftar barang yang dititipkan (TTP-01): jenis, jumlah, keterangan. Jenis baru bisa ditambahkan
// langsung, juga saat offline; Rust menggabungkannya dengan nama yang sudah ada.
import { computed, ref } from 'vue';
import { IsianPilihan, type Pilihan } from '@baitul-mustaqin/ui';
import type { JenisBarang } from '../lib/perintah';

export type BarisBarang = { jenis_barang_id: string; jumlah: number; keterangan: string };

const props = defineProps<{ jenisBarang: JenisBarang[] }>();
const emit = defineEmits<{ tambahJenis: [nama: string] }>();
const barang = defineModel<BarisBarang[]>({ required: true });

const namaJenisBaru = ref('');
const pilihanJenis = computed<Pilihan[]>(() =>
    props.jenisBarang.map((jenis) => ({ kode: jenis.id, nama: jenis.nama })),
);

function tambahBaris(): void {
    barang.value = [...barang.value, { jenis_barang_id: '', jumlah: 1, keterangan: '' }];
}

function hapusBaris(urutan: number): void {
    barang.value = barang.value.filter((_, indeks) => indeks !== urutan);
}

function tambahJenis(): void {
    if (namaJenisBaru.value.trim() === '') return;
    emit('tambahJenis', namaJenisBaru.value);
    namaJenisBaru.value = '';
}
</script>

<template>
    <fieldset class="flex flex-col gap-3">
        <legend class="judul-bagian">Barang dititipkan</legend>
        <div
            v-for="(baris, urutan) in barang"
            :key="urutan"
            class="kartu grid grid-cols-[2fr_6rem_2fr_auto] items-end gap-3"
        >
            <IsianPilihan
                v-model="baris.jenis_barang_id"
                :label="`Jenis barang ${urutan + 1}`"
                kosong="Pilih jenis barang"
                :pilihan="pilihanJenis"
            />
            <label class="flex flex-col gap-1 font-semibold">
                Jumlah
                <input v-model.number="baris.jumlah" class="isian" type="number" min="1" />
            </label>
            <label class="flex flex-col gap-1 font-semibold">
                Keterangan
                <input v-model="baris.keterangan" class="isian" maxlength="500" />
            </label>
            <button type="button" class="tombol tombol-garis" @click="hapusBaris(urutan)">
                Hapus
            </button>
        </div>
        <div class="flex flex-wrap items-end gap-3">
            <button type="button" class="tombol tombol-garis" @click="tambahBaris">
                Tambah barang
            </button>
            <label class="flex flex-col gap-1 font-semibold">
                Jenis barang baru
                <input v-model="namaJenisBaru" class="isian" @keydown.enter.prevent="tambahJenis" />
            </label>
            <button type="button" class="tombol tombol-garis" @click="tambahJenis">
                Tambah jenis
            </button>
        </div>
    </fieldset>
</template>
