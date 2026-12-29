<script setup lang="ts">
// Pencarian santri offline (SAN-03): nomor santri, atau sebagian nama dengan tanggal lahir.
// Santri yang dipilih dikirim ke halaman scan seperti kartunya dipindai; santri dengan penitipan
// aktif bisa dicetak ulang tanda terimanya (TTP-02).
import { ref } from 'vue';
import { IsianTanggal } from '@baitul-mustaqin/ui';
import TombolCetakUlang from './TombolCetakUlang.vue';
import { keteranganSantri } from '../lib/hasil-scan';
import { cariSantri, pesanDari, type HasilCari, type RingkasanSantri } from '../lib/perintah';

const emit = defineEmits<{ pilih: [santri: RingkasanSantri] }>();

const kata = ref('');
const tanggalLahir = ref('');
const hasil = ref<HasilCari | null>(null);
const galat = ref('');
const sibuk = ref(false);

async function cari(): Promise<void> {
    if (sibuk.value) return;
    sibuk.value = true;
    galat.value = '';
    try {
        hasil.value = await cariSantri(kata.value, tanggalLahir.value);
    } catch (kesalahan) {
        hasil.value = null;
        galat.value = pesanDari(kesalahan, 'Pencarian gagal.');
    } finally {
        sibuk.value = false;
    }
}
</script>

<template>
    <section class="flex flex-col gap-6" aria-labelledby="judul-cari">
        <h2 id="judul-cari" class="judul-halaman">Cari santri</h2>
        <form class="flex flex-wrap items-end gap-4" @submit.prevent="cari">
            <div class="flex min-w-64 flex-1 flex-col gap-1 font-semibold">
                <label for="kata-cari">Nomor santri atau nama</label>
                <input id="kata-cari" v-model="kata" class="isian" autocomplete="off" />
            </div>
            <IsianTanggal v-model="tanggalLahir" label="Tanggal lahir (wajib untuk nama)" />
            <button type="submit" class="tombol tombol-utama" :disabled="sibuk">Cari</button>
        </form>
        <p v-if="galat" class="pesan-galat" role="alert">{{ galat }}</p>
        <template v-else-if="hasil">
            <p v-if="hasil.santri.length === 0" role="status">Tidak ada santri yang cocok.</p>
            <ul v-else class="flex flex-col gap-2" aria-label="Hasil pencarian">
                <li
                    v-for="santri in hasil.santri"
                    :key="santri.id"
                    class="kartu flex flex-wrap items-center gap-3"
                >
                    <div class="flex-1">
                        <p class="font-semibold">{{ santri.nama }}</p>
                        <p class="teks-redup">{{ keteranganSantri(santri) }}</p>
                    </div>
                    <TombolCetakUlang v-if="santri.is_penitipan_aktif" :santri-id="santri.id" />
                    <button
                        type="button"
                        class="tombol tombol-garis"
                        @click="emit('pilih', santri)"
                    >
                        Pilih
                    </button>
                </li>
            </ul>
            <p v-if="hasil.ada_lainnya" class="teks-redup">
                Lebih dari 50 santri cocok. Persempit nama yang dicari.
            </p>
        </template>
    </section>
</template>
