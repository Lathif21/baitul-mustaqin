<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { formatTanggal } from '@baitul-mustaqin/ui';

// SAN-05, D-63: bagian kedatangan di profil. Kedatangan aktif dan riwayatnya diisi di Langkah 5;
// sampai itu status dihitung server dari jumlah kedatangan sebelumnya.
export type Kedatangan = {
    tanggalMasukPertama: string | null;
    sebelumnya: number | null;
    perluCek: boolean;
    status: string;
};

defineProps<{ santriId: string; kedatangan: Kedatangan; bolehUbah: boolean }>();
</script>

<template>
    <section>
        <h2 class="text-lg font-semibold">Kedatangan</h2>
        <dl class="mt-2 grid grid-cols-[auto_1fr] gap-x-4 gap-y-1">
            <dt class="font-medium">Status kedatangan</dt>
            <dd>{{ kedatangan.status }}</dd>
            <dt class="font-medium">Kedatangan sebelumnya</dt>
            <dd>
                <span v-if="kedatangan.sebelumnya !== null">{{ kedatangan.sebelumnya }} kali</span>
                <strong v-else>Belum diisi</strong>
                <strong v-if="kedatangan.perluCek"> · Perlu dicek (melebihi batas wajar)</strong>
            </dd>
            <dt class="font-medium">Tanggal masuk pertama</dt>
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
            class="mt-2 inline-block underline"
        >
            {{
                kedatangan.sebelumnya === null
                    ? 'Isi kedatangan sebelumnya'
                    : 'Koreksi kedatangan sebelumnya'
            }}
        </Link>
        <p class="mt-2">Kedatangan aktif dan riwayat kedatangan: belum ada kedatangan di sistem.</p>
    </section>
</template>
