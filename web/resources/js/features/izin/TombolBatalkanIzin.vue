<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';

// IZN-02: membatalkan izin yang belum dipakai. Server menolak izin yang sudah tidak aktif.
const props = defineProps<{ izinId: string }>();
const formulir = useForm({});

function batalkan(): void {
    formulir.post(`/izin/${props.izinId}/batalkan`, { preserveScroll: true });
}
</script>

<template>
    <form @submit.prevent="batalkan">
        <button
            type="submit"
            class="tombol tombol-garis tombol-kecil"
            :disabled="formulir.processing"
        >
            Batalkan izin
        </button>
    </form>
</template>
