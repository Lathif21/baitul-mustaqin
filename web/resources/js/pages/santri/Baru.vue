<script setup lang="ts">
import { Head, Link, router, useForm } from '@inertiajs/vue3';
import { IsianTanggal } from '@baitul-mustaqin/ui';
import IsianTeks from '../../components/IsianTeks.vue';
import PilihFoto from '../../features/santri/PilihFoto.vue';
import IsianDomisili from '../../features/santri/IsianDomisili.vue';
import type { DaftarWilayah, Terpilih } from '../../features/santri/PilihWilayah.vue';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// SAN-01: Admin dan DPD mendaftarkan santri. Setelah tersimpan, formulir kosong lagi untuk
// santri berikutnya dan pesan menyebut nomor santri. NIK yang sudah dipakai santri di wilayah
// pengguna menaut ke profil pemiliknya (NIK-02).
defineProps<{ wilayah: DaftarWilayah; wilayahTetap: boolean; pemilikNik: string | null }>();

const formulir = useForm({
    nama: '',
    jenis_kelamin: '',
    tempat_lahir: '',
    tanggal_lahir: '',
    nik: '',
    no_hp: '',
    email: '',
    pekerjaan: '',
    jumlah_kedatangan_sebelumnya: '',
    kode_desa: '',
    alamat_detail: '',
    rt: '',
    rw: '',
    persetujuan: false,
    foto: null as Blob | null,
});

function muatWilayah(terpilih: Terpilih): void {
    router.reload({ only: ['wilayah'], data: terpilih });
}

function simpan(): void {
    formulir.post('/santri', {
        forceFormData: true,
        preserveScroll: true,
        onSuccess: () => formulir.reset(),
    });
}
</script>

<template>
    <Head title="Daftarkan santri" />
    <LayoutUtama>
        <h1 class="text-2xl font-semibold">Daftarkan santri</h1>
        <form class="max-w-2xl space-y-4" novalidate @submit.prevent="simpan">
            <IsianTeks
                id="nama"
                v-model="formulir.nama"
                label="Nama"
                :galat="formulir.errors.nama"
            />
            <fieldset>
                <legend class="text-sm font-medium">Jenis kelamin</legend>
                <label class="mr-4">
                    <input v-model="formulir.jenis_kelamin" type="radio" value="L" /> Laki-laki
                </label>
                <label>
                    <input v-model="formulir.jenis_kelamin" type="radio" value="P" /> Perempuan
                </label>
                <p v-if="formulir.errors.jenis_kelamin" class="text-sm text-red-700">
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
                    <p v-if="formulir.errors.tanggal_lahir" class="text-sm text-red-700">
                        {{ formulir.errors.tanggal_lahir }}
                    </p>
                </div>
            </div>
            <div>
                <IsianTeks
                    id="nik"
                    v-model="formulir.nik"
                    label="NIK"
                    :galat="formulir.errors.nik"
                />
                <Link
                    v-if="pemilikNik && formulir.errors.nik"
                    :href="`/santri/${pemilikNik}`"
                    class="text-sm underline"
                >
                    Buka profil santri pemilik NIK ini
                </Link>
            </div>
            <IsianDomisili
                v-model:kode-desa="formulir.kode_desa"
                v-model:alamat="formulir.alamat_detail"
                v-model:rt="formulir.rt"
                v-model:rw="formulir.rw"
                :wilayah="wilayah"
                :tetap="wilayahTetap"
                :galat="formulir.errors"
                @pilih="muatWilayah"
            />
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
                <IsianTeks
                    id="jumlah_kedatangan_sebelumnya"
                    v-model="formulir.jumlah_kedatangan_sebelumnya"
                    label="Jumlah kedatangan sebelumnya (opsional)"
                    :galat="formulir.errors.jumlah_kedatangan_sebelumnya"
                />
            </div>
            <PilihFoto v-model="formulir.foto" :galat="formulir.errors.foto" />
            <div>
                <label class="flex items-start gap-2">
                    <input v-model="formulir.persetujuan" type="checkbox" class="mt-1" />
                    Santri menyetujui data pribadinya diolah untuk keperluan Baitul Mustaqin
                </label>
                <p v-if="formulir.errors.persetujuan" class="text-sm text-red-700">
                    {{ formulir.errors.persetujuan }}
                </p>
            </div>
            <button
                type="submit"
                class="rounded bg-teal-700 px-4 py-2 text-white"
                :disabled="formulir.processing"
            >
                Simpan
            </button>
        </form>
    </LayoutUtama>
</template>
