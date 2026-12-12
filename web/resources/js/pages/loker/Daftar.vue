<script setup lang="ts">
import { Head, router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';
import type { Loker } from '../../features/penitipan/penitipan';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// TTP-05: loker putra (PA-) dan putri (PI-). Loker tidak dihapus; Admin menambah nomor berikutnya.
const props = defineProps<{ loker: Loker[] }>();

const sejenis = (jenis: Loker['jenisKelamin']) =>
    props.loker.filter((loker) => loker.jenisKelamin === jenis);
const kelompok = computed(() => [
    { judul: 'Loker putra', jenis: 'L' as const, isi: sejenis('L') },
    { judul: 'Loker putri', jenis: 'P' as const, isi: sejenis('P') },
]);
const sedangMenambah = ref(false);

function tambah(jenis: Loker['jenisKelamin']): void {
    router.post(
        '/loker',
        { jenis_kelamin: jenis },
        {
            preserveScroll: true,
            onStart: () => (sedangMenambah.value = true),
            onFinish: () => (sedangMenambah.value = false),
        },
    );
}
</script>

<template>
    <Head title="Loker" />
    <LayoutUtama>
        <h1 class="judul-halaman">Loker</h1>
        <section v-for="satu in kelompok" :key="satu.jenis" class="mt-6">
            <div class="flex items-center justify-between">
                <h2 class="judul-bagian">{{ satu.judul }} ({{ satu.isi.length }})</h2>
                <button
                    type="button"
                    class="tombol tombol-garis"
                    :disabled="sedangMenambah"
                    @click="tambah(satu.jenis)"
                >
                    Tambah {{ satu.judul.toLowerCase() }}
                </button>
            </div>
            <ul class="mt-3 grid grid-cols-[repeat(auto-fill,minmax(7rem,1fr))] gap-2">
                <li v-for="loker in satu.isi" :key="loker.id" class="rounded border p-2">
                    <span class="font-bold">{{ loker.kode }}</span>
                    <span
                        class="label-status ml-2"
                        :class="loker.penitipanAktif === 0 ? 'label-baik' : 'label-perhatian'"
                        >{{
                            loker.penitipanAktif === 0 ? 'Kosong' : `Terisi ${loker.penitipanAktif}`
                        }}</span
                    >
                </li>
            </ul>
        </section>
    </LayoutUtama>
</template>
