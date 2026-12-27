<script setup lang="ts">
import { formatTanggal, ukuranAlamat } from '@baitul-mustaqin/ui';
import { computed } from 'vue';
import type { IsiKartu } from './kartu';

// KRT-01, KRT-02, D-23, D-24: satu template kartu santri CR80 landscape, sama untuk putra dan
// putri. Ganti tata letak di file ini saja saat desain final datang.
const props = defineProps<{ kartu: IsiKartu }>();

const LABEL_JENIS_KELAMIN = { L: 'Laki-laki', P: 'Perempuan' } as const;

const lahir = computed(() => {
    const { tempatLahir, tanggalLahir } = props.kartu;
    const tanggal = tanggalLahir ? formatTanggal(tanggalLahir) : null;
    return [tempatLahir, tanggal].filter(Boolean).join(', ');
});

const ukuran = computed(() => ukuranAlamat(props.kartu.alamat));
</script>

<template>
    <article class="kartu-santri" aria-label="Kartu santri">
        <h2 class="kartu-santri__judul">Kartu Santri</h2>
        <div class="kartu-santri__isi">
            <img
                v-if="kartu.adaFoto"
                :src="`/santri/${kartu.santriId}/foto`"
                alt="Foto santri"
                class="kartu-santri__foto"
            />
            <div v-else class="kartu-santri__foto kartu-santri__foto--kosong">Tanpa foto</div>
            <dl class="kartu-santri__data">
                <dt>Nama</dt>
                <dd class="font-semibold">{{ kartu.nama }}</dd>
                <dt>No. santri</dt>
                <dd>{{ kartu.nomor ?? '-' }}</dd>
                <template v-if="lahir">
                    <dt>TTL</dt>
                    <dd>{{ lahir }}</dd>
                </template>
                <dt>Kelamin</dt>
                <dd>{{ LABEL_JENIS_KELAMIN[kartu.jenisKelamin] }}</dd>
                <template v-if="kartu.pekerjaan">
                    <dt>Pekerjaan</dt>
                    <dd>{{ kartu.pekerjaan }}</dd>
                </template>
                <template v-if="kartu.alamat.length > 0">
                    <dt>Alamat</dt>
                    <dd :class="`kartu-santri__alamat--${ukuran}`">
                        <span v-for="baris in kartu.alamat" :key="baris" class="block">
                            {{ baris }}
                        </span>
                    </dd>
                </template>
            </dl>
            <img v-if="kartu.qr" :src="kartu.qr" alt="QR nomor santri" class="kartu-santri__qr" />
        </div>
    </article>
</template>

<style scoped>
.kartu-santri {
    width: 85.6mm;
    height: 54mm;
    padding: 2.5mm 3mm;
    overflow: hidden;
    border: 1px solid #d4d4d4;
    border-radius: 3mm;
    background: #fff;
    color: #111;
    font-size: 6.5pt;
    line-height: 1.25;
}

.kartu-santri__judul {
    margin-bottom: 1.5mm;
    text-align: center;
    font-size: 9pt;
    font-weight: 700;
    letter-spacing: 0.05em;
}

.kartu-santri__isi {
    display: grid;
    grid-template-columns: 19mm 1fr 15mm;
    gap: 2mm;
    align-items: start;
}

.kartu-santri__foto {
    width: 19mm;
    height: 25.3mm;
    object-fit: cover;
    border: 1px solid #d4d4d4;
}

.kartu-santri__foto--kosong {
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 5.5pt;
    text-align: center;
}

.kartu-santri__data {
    display: grid;
    grid-template-columns: auto 1fr;
    column-gap: 1.5mm;
    max-height: 41mm;
    overflow: hidden;
}

.kartu-santri__data dt {
    color: #525252;
}

.kartu-santri__qr {
    width: 15mm;
    height: 15mm;
    align-self: end;
}

.kartu-santri__alamat--normal {
    font-size: 6.5pt;
}

.kartu-santri__alamat--kecil {
    font-size: 5.5pt;
}

.kartu-santri__alamat--terkecil {
    font-size: 4.5pt;
}

@media print {
    .kartu-santri {
        border: none;
        border-radius: 0;
    }
}
</style>
