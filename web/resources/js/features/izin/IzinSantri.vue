<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import type { IzinSantri } from './izin';
import TombolBatalkanIzin from './TombolBatalkanIzin.vue';

// IZN-01, IZN-02: bagian izin di profil santri: izin aktif yang bisa dibatalkan, atau tautan
// penerbitan, atau alasan izin belum bisa terbit.
defineProps<{ santriId: string; izin: IzinSantri }>();
</script>

<template>
    <section class="kartu space-y-3" aria-labelledby="judul-izin-santri">
        <h2 id="judul-izin-santri" class="judul-bagian">Izin</h2>
        <template v-if="izin.aktif">
            <p>
                <span class="label-status label-baik">Izin aktif</span>
                berlaku sampai {{ formatTanggalWaktu(izin.aktif.kedaluwarsaAt) }}.
            </p>
            <TombolBatalkanIzin :izin-id="izin.aktif.id" />
        </template>
        <p v-else-if="izin.penolakan" class="kotak-peringatan">{{ izin.penolakan.pesan }}</p>
        <Link v-else :href="`/santri/${santriId}/izin`" class="tombol tombol-utama tombol-kecil">
            Terbitkan izin
        </Link>
    </section>
</template>
