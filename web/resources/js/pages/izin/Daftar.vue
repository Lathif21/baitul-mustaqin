<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import { LABEL_STATUS_IZIN, type StatusIzin } from '../../features/izin/izin';
import TombolBatalkanIzin from '../../features/izin/TombolBatalkanIzin.vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// IZN-03: izin di wilayah pengguna (DPD: wilayahnya, Admin: semua), terbaru dulu, 50 per
// halaman, bisa disaring per status. Query string hanya berisi status dan nomor halaman.
type BarisIzin = {
    id: string;
    santriId: string;
    nomor: string | null;
    nama: string;
    kabkota: string;
    diterbitkanAt: string;
    kedaluwarsaAt: string;
    status: StatusIzin;
    penerbit: string | null;
};

defineProps<{
    daftar: {
        izin: BarisIzin[];
        halaman: number;
        adaBerikutnya: boolean;
        status: StatusIzin | null;
    };
}>();

const SARINGAN: (StatusIzin | null)[] = [null, 'aktif', 'dipakai', 'kedaluwarsa', 'dibatalkan'];

function alamat(status: StatusIzin | null, halaman: number): string {
    const query = new URLSearchParams();
    if (status) query.set('status', status);
    if (halaman > 1) query.set('halaman', String(halaman));
    const teks = query.toString();
    return teks ? `/izin?${teks}` : '/izin';
}
</script>

<template>
    <Head title="Izin" />
    <LayoutUtama>
        <h1 class="judul-halaman">Izin</h1>
        <nav aria-label="Saringan status izin" class="flex flex-wrap gap-2">
            <Link
                v-for="pilihan in SARINGAN"
                :key="pilihan ?? 'semua'"
                :href="alamat(pilihan, 1)"
                :aria-current="pilihan === daftar.status ? 'true' : undefined"
                class="tombol tombol-kecil"
                :class="pilihan === daftar.status ? 'tombol-utama' : 'tombol-garis'"
            >
                {{ pilihan ? LABEL_STATUS_IZIN[pilihan] : 'Semua izin' }}
            </Link>
        </nav>
        <p v-if="daftar.izin.length === 0">Belum ada izin yang cocok di wilayah Anda.</p>
        <div v-else class="bingkai-tabel">
            <table class="tabel">
                <thead>
                    <tr>
                        <th>Santri</th>
                        <th>Kab/kota</th>
                        <th>Terbit</th>
                        <th>Berlaku sampai</th>
                        <th>Status</th>
                        <th>Penerbit</th>
                        <th><span class="sr-only">Aksi</span></th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="izin in daftar.izin" :key="izin.id">
                        <td>
                            <Link :href="`/santri/${izin.santriId}`" class="tautan">
                                {{ izin.nama }}
                            </Link>
                            <span class="block teks-redup text-base">{{ izin.nomor ?? '-' }}</span>
                        </td>
                        <td>{{ izin.kabkota }}</td>
                        <td class="whitespace-nowrap">
                            {{ formatTanggalWaktu(izin.diterbitkanAt) }}
                        </td>
                        <td class="whitespace-nowrap">
                            {{ formatTanggalWaktu(izin.kedaluwarsaAt) }}
                        </td>
                        <td>
                            <span
                                class="label-status"
                                :class="izin.status === 'aktif' ? 'label-baik' : 'label-perhatian'"
                                >{{ LABEL_STATUS_IZIN[izin.status] }}</span
                            >
                        </td>
                        <td>{{ izin.penerbit ?? '-' }}</td>
                        <td>
                            <TombolBatalkanIzin v-if="izin.status === 'aktif'" :izin-id="izin.id" />
                        </td>
                    </tr>
                </tbody>
            </table>
        </div>
        <nav aria-label="Halaman" class="flex gap-4">
            <Link
                v-if="daftar.halaman > 1"
                :href="alamat(daftar.status, daftar.halaman - 1)"
                class="tautan"
            >
                Sebelumnya
            </Link>
            <span>Halaman {{ daftar.halaman }}</span>
            <Link
                v-if="daftar.adaBerikutnya"
                :href="alamat(daftar.status, daftar.halaman + 1)"
                class="tautan"
            >
                Berikutnya
            </Link>
        </nav>
    </LayoutUtama>
</template>
