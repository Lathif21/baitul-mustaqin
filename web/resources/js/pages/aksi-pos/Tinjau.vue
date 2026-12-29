<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import type { AksiPos } from '../../features/aksi-pos/aksi-pos';
import RingkasanAksiPos from '../../features/aksi-pos/RingkasanAksiPos.vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// OFF-02, D-83: Admin menandai aksi pos yang ditolak sudah ditinjau, dengan catatan wajib.
const props = defineProps<{ aksi: AksiPos }>();

const formulir = useForm({ catatan: '' });

function simpan(): void {
    formulir.post(`/aksi-pos/${props.aksi.id}/tinjau`);
}
</script>

<template>
    <Head title="Tinjau aksi pos" />
    <LayoutUtama>
        <div class="max-w-2xl space-y-6">
            <h1 class="judul-halaman">Tinjau aksi pos</h1>
            <RingkasanAksiPos :aksi="aksi" />
            <p v-if="aksi.tinjauan" class="kotak-info">
                Sudah ditinjau oleh {{ aksi.tinjauan.oleh ?? '-' }} pada
                {{ formatTanggalWaktu(aksi.tinjauan.waktu) }}: {{ aksi.tinjauan.catatan }}
            </p>
            <form v-else class="space-y-4" novalidate @submit.prevent="simpan">
                <div>
                    <label for="catatan" class="label-isian">Catatan tinjauan</label>
                    <p id="catatan-bantuan" class="teks-redup text-base">
                        Tulis apa yang terjadi dan tindak lanjutnya, paling panjang 500 karakter.
                    </p>
                    <textarea
                        id="catatan"
                        v-model="formulir.catatan"
                        rows="4"
                        maxlength="500"
                        class="isian mt-1 w-full"
                        :aria-invalid="formulir.errors.catatan ? 'true' : undefined"
                        aria-describedby="catatan-bantuan catatan-galat"
                    ></textarea>
                    <p v-if="formulir.errors.catatan" id="catatan-galat" class="pesan-galat">
                        {{ formulir.errors.catatan }}
                    </p>
                </div>
                <div class="flex items-center gap-4">
                    <button
                        type="submit"
                        class="tombol tombol-utama"
                        :disabled="formulir.processing"
                    >
                        Tandai sudah ditinjau
                    </button>
                    <Link href="/aksi-pos" class="tautan">Batal</Link>
                </div>
            </form>
        </div>
    </LayoutUtama>
</template>
