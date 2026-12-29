<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import { ref } from 'vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// D-101: Admin menghapus data pribadi santri atas permintaan (hak hapus UU PDP). Tidak bisa
// dibatalkan, jadi Admin mencentang pernyataan dulu.
const props = defineProps<{
    santri: { id: string; nomor: string | null; nama: string };
}>();

const yakin = ref(false);
const formulir = useForm<{ hapus?: string }>({});

function hapus(): void {
    formulir.post(`/santri/${props.santri.id}/hapus`, { preserveScroll: true });
}
</script>

<template>
    <Head title="Hapus data pribadi santri" />
    <LayoutUtama>
        <h1 class="judul-halaman">Hapus data pribadi santri</h1>
        <form class="max-w-2xl space-y-4" @submit.prevent="hapus">
            <p class="text-lg font-semibold">
                {{ santri.nama
                }}<span v-if="santri.nomor" class="teks-redup"> · {{ santri.nomor }}</span>
            </p>
            <div class="kotak-peringatan space-y-2">
                <p>
                    Nama, NIK, tempat dan tanggal lahir, pekerjaan, no. HP, email, foto, data lama,
                    serta alamat detail dan RT/RW akan dihapus dan tidak bisa dikembalikan.
                </p>
                <p>
                    Santri hilang dari daftar, pencarian, dan aplikasi pos. Riwayat kedatangan tetap
                    tersimpan tanpa identitas.
                </p>
            </div>
            <label class="flex items-start gap-2">
                <input v-model="yakin" type="checkbox" class="mt-1" />
                <span
                    >Santri meminta datanya dihapus, dan saya mengerti ini tidak bisa
                    dibatalkan.</span
                >
            </label>
            <p v-if="formulir.errors.hapus" class="pesan-galat" role="alert">
                {{ formulir.errors.hapus }}
            </p>
            <div class="flex gap-4">
                <button
                    type="submit"
                    class="tombol tombol-bahaya"
                    :disabled="!yakin || formulir.processing"
                >
                    Hapus data pribadi
                </button>
                <Link :href="`/santri/${santri.id}`" class="tombol tombol-garis">Batal</Link>
            </div>
        </form>
    </LayoutUtama>
</template>
