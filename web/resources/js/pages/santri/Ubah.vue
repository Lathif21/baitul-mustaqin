<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import { IsianTanggal } from '@baitul-mustaqin/ui';
import IsianTeks from '../../components/IsianTeks.vue';
import PilihFoto from '../../features/santri/PilihFoto.vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// D-100: Admin mengoreksi data santri (hak koreksi UU PDP). NIK dan domisili punya halamannya
// sendiri; foto hanya diganti bila dipilih yang baru.
const props = defineProps<{
    santri: {
        id: string;
        nama: string;
        jenisKelamin: 'L' | 'P';
        tempatLahir: string | null;
        tanggalLahir: string | null;
        noHp: string | null;
        email: string | null;
        pekerjaan: string | null;
        adaFoto: boolean;
    };
}>();

const formulir = useForm({
    nama: props.santri.nama,
    jenis_kelamin: props.santri.jenisKelamin as string,
    tempat_lahir: props.santri.tempatLahir ?? '',
    tanggal_lahir: props.santri.tanggalLahir ?? '',
    no_hp: props.santri.noHp ?? '',
    email: props.santri.email ?? '',
    pekerjaan: props.santri.pekerjaan ?? '',
    foto: null as Blob | null,
});

function simpan(): void {
    formulir.post(`/santri/${props.santri.id}/ubah`, {
        forceFormData: true,
        preserveScroll: true,
    });
}
</script>

<template>
    <Head title="Ubah data santri" />
    <LayoutUtama>
        <h1 class="judul-halaman">Ubah data santri</h1>
        <form class="max-w-2xl space-y-4" novalidate @submit.prevent="simpan">
            <IsianTeks
                id="nama"
                v-model="formulir.nama"
                label="Nama"
                :galat="formulir.errors.nama"
            />
            <fieldset>
                <legend class="label-isian">Jenis kelamin</legend>
                <label class="mr-4">
                    <input v-model="formulir.jenis_kelamin" type="radio" value="L" /> Laki-laki
                </label>
                <label>
                    <input v-model="formulir.jenis_kelamin" type="radio" value="P" /> Perempuan
                </label>
                <p v-if="formulir.errors.jenis_kelamin" class="pesan-galat">
                    {{ formulir.errors.jenis_kelamin }}
                </p>
            </fieldset>
            <div class="grid gap-4 sm:grid-cols-2">
                <IsianTeks
                    id="tempat_lahir"
                    v-model="formulir.tempat_lahir"
                    label="Tempat lahir"
                    :galat="formulir.errors.tempat_lahir"
                />
                <div>
                    <IsianTanggal v-model="formulir.tanggal_lahir" label="Tanggal lahir" />
                    <p v-if="formulir.errors.tanggal_lahir" class="pesan-galat">
                        {{ formulir.errors.tanggal_lahir }}
                    </p>
                </div>
            </div>
            <div class="grid gap-4 sm:grid-cols-2">
                <IsianTeks
                    id="no_hp"
                    v-model="formulir.no_hp"
                    label="No. HP"
                    :galat="formulir.errors.no_hp"
                />
                <IsianTeks
                    id="email"
                    v-model="formulir.email"
                    label="Email (opsional)"
                    :galat="formulir.errors.email"
                />
                <IsianTeks
                    id="pekerjaan"
                    v-model="formulir.pekerjaan"
                    label="Pekerjaan (opsional)"
                />
            </div>
            <div>
                <p class="teks-redup mb-2">
                    {{
                        santri.adaFoto
                            ? 'Pilih foto baru hanya bila foto lama perlu diganti.'
                            : 'Santri belum punya foto.'
                    }}
                </p>
                <PilihFoto v-model="formulir.foto" :galat="formulir.errors.foto" />
            </div>
            <div class="flex gap-4">
                <button type="submit" class="tombol tombol-utama" :disabled="formulir.processing">
                    Simpan
                </button>
                <Link :href="`/santri/${santri.id}`" class="tombol tombol-garis">Batal</Link>
            </div>
        </form>
    </LayoutUtama>
</template>
