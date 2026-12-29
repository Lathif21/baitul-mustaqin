<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { formatTanggal } from '@baitul-mustaqin/ui';
import KedatanganAktif from './KedatanganAktif.vue';
import RiwayatKedatangan from './RiwayatKedatangan.vue';
import type { Kedatangan } from './kedatangan';

// SAN-05, D-63, D-82: bagian kedatangan di profil. Status dihitung server dari kedatangan
// sebelumnya dan kedatangan di sistem (KED-03).

defineProps<{ santriId: string; kedatangan: Kedatangan; bolehUbah: boolean }>();
</script>

<template>
    <section class="kartu">
        <h2 class="judul-bagian">Kedatangan</h2>
        <dl class="mt-2 grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
            <dt class="teks-redup">Status kedatangan</dt>
            <dd>{{ kedatangan.status }}</dd>
            <dt class="teks-redup">Kedatangan sebelumnya</dt>
            <dd>
                <span v-if="kedatangan.sebelumnya !== null">{{ kedatangan.sebelumnya }} kali</span>
                <strong v-else>Belum diisi</strong>
                <strong v-if="kedatangan.perluCek"> · Perlu dicek (melebihi batas wajar)</strong>
            </dd>
            <dt class="teks-redup">Tanggal masuk pertama</dt>
            <dd>
                {{
                    kedatangan.tanggalMasukPertama
                        ? formatTanggal(kedatangan.tanggalMasukPertama)
                        : '-'
                }}
            </dd>
        </dl>
        <Link
            v-if="bolehUbah"
            :href="`/santri/${santriId}/kedatangan-sebelumnya`"
            class="tautan mt-2 inline-block"
        >
            {{
                kedatangan.sebelumnya === null
                    ? 'Isi kedatangan sebelumnya'
                    : 'Koreksi kedatangan sebelumnya'
            }}
        </Link>
        <KedatanganAktif v-if="kedatangan.aktif" :aktif="kedatangan.aktif" />
        <RiwayatKedatangan
            v-if="kedatangan.riwayat.length > 0"
            :riwayat="kedatangan.riwayat"
            :boleh-ubah="bolehUbah"
        />
        <p v-else class="mt-2">Belum ada kedatangan di sistem.</p>
    </section>
</template>
