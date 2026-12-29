<script setup lang="ts">
// Indikator sinkron yang selalu terlihat (OFF-03): online/offline, antrean, sinkron terakhir,
// dan tombol sinkron manual.
import { computed, ref } from 'vue';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import { pesanDari, sinkronkanSekarang, type StatusSinkron } from '../lib/perintah';

const props = defineProps<{ status: StatusSinkron }>();
const emit = defineEmits<{ berubah: [] }>();

const sibuk = ref(false);
const galat = ref('');

const terakhir = computed(() =>
    props.status.sinkron_terakhir_at
        ? formatTanggalWaktu(props.status.sinkron_terakhir_at)
        : 'belum pernah',
);

async function sinkronkan(): Promise<void> {
    if (sibuk.value) return;
    sibuk.value = true;
    galat.value = '';
    try {
        await sinkronkanSekarang();
    } catch (kesalahan) {
        galat.value = pesanDari(kesalahan, 'Sinkronisasi gagal.');
    } finally {
        sibuk.value = false;
        emit('berubah');
    }
}
</script>

<template>
    <div class="kartu flex flex-wrap items-center gap-4 text-sm" role="status">
        <span class="font-semibold">{{ status.is_online ? 'Online' : 'Offline' }}</span>
        <span>Antrean: {{ status.jumlah_antrean }}</span>
        <span>Sinkron terakhir: {{ terakhir }}</span>
        <span class="teks-redup flex-1">{{ status.nama_perangkat }}</span>
        <button type="button" class="tombol tombol-garis" :disabled="sibuk" @click="sinkronkan">
            {{ sibuk ? 'Menyinkronkan…' : 'Sinkronkan' }}
        </button>
        <p v-if="galat" class="pesan-galat w-full" role="alert">{{ galat }}</p>
    </div>
</template>
