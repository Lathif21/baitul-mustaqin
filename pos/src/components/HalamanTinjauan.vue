<script setup lang="ts">
// Aksi yang ditolak server (OFF-02). Aksi tidak hilang: Admin meninjaunya di web, lalu
// membuangnya dari daftar ini dengan "Sudah ditinjau di web" (D-93).
import { onMounted, ref } from 'vue';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import { daftarPerluDitinjau, pesanDari, sudahDitinjau, type AksiDitolak } from '../lib/perintah';

const emit = defineEmits<{ berubah: [] }>();

const daftar = ref<AksiDitolak[]>([]);
const galat = ref('');

const NAMA_JENIS: Record<string, string> = {
    scan_masuk: 'Scan masuk',
    scan_keluar: 'Scan keluar',
    jenis_barang_baru: 'Jenis barang baru',
};

async function muat(): Promise<void> {
    try {
        daftar.value = await daftarPerluDitinjau();
    } catch (kesalahan) {
        galat.value = pesanDari(kesalahan, 'Daftar perlu ditinjau gagal dimuat.');
    }
}

async function tandai(aksi: AksiDitolak): Promise<void> {
    try {
        await sudahDitinjau(aksi.id);
        await muat();
        emit('berubah');
    } catch (kesalahan) {
        galat.value = pesanDari(kesalahan, 'Aksi gagal ditandai.');
    }
}

onMounted(muat);
</script>

<template>
    <section class="flex flex-col gap-6" aria-labelledby="judul-tinjauan">
        <h2 id="judul-tinjauan" class="judul-halaman">Perlu ditinjau</h2>
        <p class="teks-redup">
            Aksi ini ditolak server. Tinjau di web pada menu "Aksi pos ditolak", lalu tandai di
            sini.
        </p>
        <p v-if="galat" class="pesan-galat" role="alert">{{ galat }}</p>
        <p v-if="daftar.length === 0" role="status">Tidak ada aksi yang perlu ditinjau.</p>
        <ul v-else class="flex flex-col gap-2" aria-label="Aksi ditolak">
            <li v-for="aksi in daftar" :key="aksi.id" class="kartu flex items-center gap-4">
                <div class="flex-1">
                    <p class="font-semibold">{{ NAMA_JENIS[aksi.jenis] ?? aksi.jenis }}</p>
                    <p class="teks-redup">
                        {{ formatTanggalWaktu(aksi.terjadi_at) }} · alasan: {{ aksi.kode }}
                    </p>
                </div>
                <button type="button" class="tombol tombol-garis" @click="tandai(aksi)">
                    Sudah ditinjau di web
                </button>
            </li>
        </ul>
    </section>
</template>
