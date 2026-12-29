<script setup lang="ts">
// Scan keluar (KED-02): kedatangan aktif santri, alasan bila keluar sebelum seminggu (OP-01), dan
// pengembalian barang titipan (TTP-03). Tanda terima atau kartu santri discan di isian scan
// halaman, lalu diteruskan ke `terimaScan`; Rust yang mencocokkannya (D-28, D-29).
import { ref, watch } from 'vue';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import { notifikasiScan, type Notifikasi } from '../lib/hasil-scan';
import {
    catatScanKeluar,
    cocokkanPengambilan,
    pesanDari,
    type HasilCatatKeluar,
    type HasilScan,
    type KonfirmasiPengambilan,
    type PilihanKeluar,
    type RingkasanSantri,
} from '../lib/perintah';

const props = defineProps<{ santri: RingkasanSantri; pilihan: PilihanKeluar }>();
const emit = defineEmits<{ selesai: [hasil: HasilCatatKeluar]; batal: [] }>();

const alasan = ref('');
const isHilang = ref(false);
const konfirmasi = ref<KonfirmasiPengambilan | null>(null);
const galat = ref('');
const sibuk = ref(false);

watch(isHilang, () => (konfirmasi.value = null));

function buktiDari(hasil: HasilScan): KonfirmasiPengambilan | Notifikasi {
    if (hasil.jenis === 'tanda_terima') return { cara: 'tanda_terima', kode: hasil.kode };
    if (hasil.jenis !== 'kartu_santri') return notifikasiScan(hasil);
    if (isHilang.value) return { cara: 'kartu_santri', santri_id: hasil.santri.id };
    return {
        nada: 'info',
        judul: 'Scan tanda terima',
        pesan: 'Bila tanda terima hilang, pilih "Tanda terima hilang" lalu scan kartu santri.',
    };
}

/** Hasil scan selama form terbuka: bukti pengambilan barang. */
async function terimaScan(hasil: HasilScan): Promise<Notifikasi> {
    if (props.pilihan.penitipan === null) {
        return { nada: 'info', judul: 'Santri ini tidak menitipkan barang.' };
    }
    const bukti = buktiDari(hasil);
    if ('nada' in bukti) return bukti;
    try {
        await cocokkanPengambilan(props.santri.id, bukti);
        konfirmasi.value = bukti;
        return { nada: 'berhasil', judul: 'Barang cocok', pesan: 'Serahkan barang ke santri.' };
    } catch (kesalahan) {
        return { nada: 'ditolak', judul: pesanDari(kesalahan, 'Bukti tidak cocok.') };
    }
}

defineExpose({ terimaScan });

async function simpan(): Promise<void> {
    if (sibuk.value) return;
    sibuk.value = true;
    galat.value = '';
    try {
        const alasanKeluar = props.pilihan.is_keluar_sebelum_seminggu ? alasan.value : null;
        emit(
            'selesai',
            await catatScanKeluar({
                santri_id: props.santri.id,
                alasan_keluar_awal: alasanKeluar,
                pengambilan: konfirmasi.value,
            }),
        );
    } catch (kesalahan) {
        galat.value = pesanDari(kesalahan, 'Scan keluar gagal dicatat.');
    } finally {
        sibuk.value = false;
    }
}
</script>

<template>
    <form class="kartu flex flex-col gap-5" aria-label="Scan keluar" @submit.prevent="simpan">
        <p>Kamar {{ pilihan.kamar_nomor }} · masuk {{ formatTanggalWaktu(pilihan.waktu_masuk) }}</p>
        <div v-if="pilihan.is_keluar_sebelum_seminggu" class="flex flex-col gap-1 font-semibold">
            <p role="status">Keluar sebelum seminggu: alasan wajib diisi.</p>
            <label for="alasan-keluar">Alasan keluar</label>
            <textarea
                id="alasan-keluar"
                v-model="alasan"
                class="isian"
                rows="2"
                maxlength="500"
            ></textarea>
        </div>
        <section v-if="pilihan.penitipan" class="flex flex-col gap-2" aria-label="Barang titipan">
            <h3 class="font-semibold">Barang titipan · loker {{ pilihan.penitipan.loker_kode }}</h3>
            <ul class="list-disc pl-6">
                <li v-for="(barang, indeks) in pilihan.penitipan.barang" :key="indeks">
                    {{ barang.jenis }} × {{ barang.jumlah }}
                    <span v-if="barang.keterangan" class="teks-redup">
                        · {{ barang.keterangan }}
                    </span>
                </li>
            </ul>
            <label class="flex items-center gap-2 font-semibold">
                <input v-model="isHilang" type="checkbox" class="size-5" />
                Tanda terima hilang
            </label>
            <p role="status">
                <template v-if="konfirmasi">Barang dikonfirmasi dikembalikan.</template>
                <template v-else-if="isHilang">Scan kartu santri untuk konfirmasi.</template>
                <template v-else>Scan tanda terima untuk mengembalikan barang.</template>
            </p>
        </section>
        <p v-if="galat" class="pesan-galat" role="alert">{{ galat }}</p>
        <div class="flex gap-3">
            <button
                type="submit"
                class="tombol tombol-utama"
                :disabled="sibuk || (pilihan.penitipan !== null && konfirmasi === null)"
            >
                Simpan scan keluar
            </button>
            <button type="button" class="tombol tombol-garis" @click="emit('batal')">Batal</button>
        </div>
    </form>
</template>
