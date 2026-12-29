<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import RiwayatKejadian from '../../features/penitipan/RiwayatKejadian.vue';
import {
    JENIS_KEJADIAN,
    LABEL_JENIS_KEJADIAN,
    type Kejadian,
    type PenitipanKejadian,
} from '../../features/penitipan/kejadian';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// TTP-04, D-85: Admin mencatat kejadian penitipan (hilang, rusak, tidak sesuai) dengan keterangan
// wajib, juga untuk penitipan yang sudah diambil.
const props = defineProps<{ penitipan: PenitipanKejadian; kejadian: Kejadian[] }>();

const formulir = useForm({ jenis: '', keterangan: '' });

function simpan(): void {
    formulir.post(`/penitipan/${props.penitipan.id}/kejadian`, {
        onSuccess: () => formulir.reset(),
    });
}
</script>

<template>
    <Head title="Kejadian penitipan" />
    <LayoutUtama>
        <div class="max-w-2xl space-y-6">
            <h1 class="judul-halaman">Kejadian penitipan</h1>
            <p>
                {{ penitipan.santri.nama }} ({{ penitipan.santri.nomor ?? 'tanpa nomor' }}), loker
                {{ penitipan.loker }}, dititipkan {{ formatTanggalWaktu(penitipan.dititipkanAt) }},
                {{
                    penitipan.diambilAt
                        ? `diambil ${formatTanggalWaktu(penitipan.diambilAt)}`
                        : 'belum diambil'
                }}.
            </p>
            <form class="space-y-4" novalidate @submit.prevent="simpan">
                <fieldset>
                    <legend class="label-isian">Jenis kejadian</legend>
                    <div class="mt-1 flex flex-wrap gap-4">
                        <label v-for="jenis in JENIS_KEJADIAN" :key="jenis" class="flex gap-2">
                            <input
                                v-model="formulir.jenis"
                                type="radio"
                                name="jenis"
                                :value="jenis"
                                aria-describedby="jenis-galat"
                            />
                            {{ LABEL_JENIS_KEJADIAN[jenis] }}
                        </label>
                    </div>
                    <p v-if="formulir.errors.jenis" id="jenis-galat" class="pesan-galat">
                        {{ formulir.errors.jenis }}
                    </p>
                </fieldset>
                <div>
                    <label for="keterangan" class="label-isian">Keterangan</label>
                    <textarea
                        id="keterangan"
                        v-model="formulir.keterangan"
                        rows="3"
                        maxlength="500"
                        class="isian mt-1 w-full"
                        :aria-invalid="formulir.errors.keterangan ? 'true' : undefined"
                        aria-describedby="keterangan-galat"
                    ></textarea>
                    <p v-if="formulir.errors.keterangan" id="keterangan-galat" class="pesan-galat">
                        {{ formulir.errors.keterangan }}
                    </p>
                </div>
                <div class="flex items-center gap-4">
                    <button
                        type="submit"
                        class="tombol tombol-utama"
                        :disabled="formulir.processing"
                    >
                        Catat kejadian
                    </button>
                    <Link :href="`/santri/${penitipan.santri.id}`" class="tautan">
                        Kembali ke profil
                    </Link>
                </div>
            </form>
            <RiwayatKejadian v-if="kejadian.length > 0" :kejadian="kejadian" />
            <p v-else>Belum ada kejadian untuk penitipan ini.</p>
        </div>
    </LayoutUtama>
</template>
