<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue';

// Kamera perangkat (FOTO-01): satu jepretan menjadi gambar untuk di-crop. Kamera dimatikan
// begitu komponen ditutup.
const emit = defineEmits<{ jepret: [gambar: Blob]; batal: [] }>();

const video = ref<HTMLVideoElement | null>(null);
const galat = ref('');
/** Jepret baru bisa setelah video menampilkan gambar. */
const isSiap = ref(false);
let aliran: MediaStream | null = null;

onMounted(async () => {
    try {
        aliran = await navigator.mediaDevices.getUserMedia({ video: { facingMode: 'user' } });
        if (video.value) video.value.srcObject = aliran;
    } catch {
        galat.value = 'Kamera tidak bisa dibuka. Izinkan kamera di peramban, atau pilih file.';
    }
});

onBeforeUnmount(() => aliran?.getTracks().forEach((jalur) => jalur.stop()));

function jepret(): void {
    const sumber = video.value;
    if (sumber === null || !isSiap.value) return;
    const kanvas = document.createElement('canvas');
    kanvas.width = sumber.videoWidth;
    kanvas.height = sumber.videoHeight;
    kanvas.getContext('2d')?.drawImage(sumber, 0, 0);
    kanvas.toBlob((gambar) => gambar && emit('jepret', gambar), 'image/jpeg', 0.92);
}
</script>

<template>
    <div class="space-y-3">
        <p v-if="galat" role="alert" class="text-sm text-red-700">{{ galat }}</p>
        <video
            v-else
            ref="video"
            autoplay
            playsinline
            muted
            class="w-full max-w-sm rounded border"
            aria-label="Pratinjau kamera"
            @loadeddata="isSiap = true"
        ></video>
        <div class="flex gap-3">
            <button
                v-if="!galat"
                type="button"
                class="rounded bg-teal-700 px-3 py-1 text-white disabled:opacity-50"
                :disabled="!isSiap"
                @click="jepret"
            >
                Jepret
            </button>
            <button type="button" class="rounded border px-3 py-1" @click="emit('batal')">
                Tutup kamera
            </button>
        </div>
    </div>
</template>
