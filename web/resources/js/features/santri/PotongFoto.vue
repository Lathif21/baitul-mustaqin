<script setup lang="ts">
import {
    areaPotong,
    batasiPosisi,
    posisiAwal,
    ubahZoom,
    UKURAN_FOTO,
    ZOOM_MAKS,
    type Posisi,
    type Ruang,
} from '@baitul-mustaqin/ui';
import { computed, ref } from 'vue';

// Crop 3:4 di peramban (FOTO-02): gambar digeser di belakang bingkai tetap dan diperbesar
// dengan slider; hasilnya JPEG 600 × 800 px.
const props = defineProps<{ sumber: string }>();
const emit = defineEmits<{ selesai: [foto: Blob]; batal: [] }>();

const BINGKAI = { lebar: 240, tinggi: 320 };
const gambar = ref<HTMLImageElement | null>(null);
const ruang = ref<Ruang | null>(null);
const posisi = ref<Posisi>({ x: 0, y: 0, zoom: 1 });
let seret: { x: number; y: number } | null = null;
// Crop dan encoding JPEG bisa makan beberapa detik di perangkat lambat; tombol dikunci selama itu.
const isMemproses = ref(false);

const gaya = computed(() => {
    if (ruang.value === null) return {};
    const { gambar: ukuran } = ruang.value;
    const skala = Math.max(BINGKAI.lebar / ukuran.lebar, BINGKAI.tinggi / ukuran.tinggi);
    const lebar = ukuran.lebar * skala * posisi.value.zoom;
    return { width: `${lebar}px`, left: `${posisi.value.x}px`, top: `${posisi.value.y}px` };
});

function siapkan(): void {
    const img = gambar.value;
    if (img === null) return;
    ruang.value = {
        gambar: { lebar: img.naturalWidth, tinggi: img.naturalHeight },
        bingkai: BINGKAI,
    };
    posisi.value = posisiAwal(ruang.value);
}

function mulaiSeret(event: PointerEvent): void {
    seret = { x: event.clientX, y: event.clientY };
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
}

function geser(event: PointerEvent): void {
    if (seret === null || ruang.value === null) return;
    const x = posisi.value.x + event.clientX - seret.x;
    const y = posisi.value.y + event.clientY - seret.y;
    seret = { x: event.clientX, y: event.clientY };
    posisi.value = batasiPosisi({ ...posisi.value, x, y }, ruang.value);
}

function perbesar(event: Event): void {
    if (ruang.value === null) return;
    const zoom = Number((event.target as HTMLInputElement).value);
    posisi.value = ubahZoom(posisi.value, zoom, ruang.value);
}

/** Bagian gambar di dalam bingkai, digambar ulang pada kanvas 600 × 800 px. */
function kanvasPotongan(img: HTMLImageElement, ruangGambar: Ruang): HTMLCanvasElement {
    const kanvas = document.createElement('canvas');
    const { lebar, tinggi } = UKURAN_FOTO;
    kanvas.width = lebar;
    kanvas.height = tinggi;
    const area = areaPotong(posisi.value, ruangGambar);
    kanvas
        .getContext('2d')
        ?.drawImage(img, area.x, area.y, area.lebar, area.tinggi, 0, 0, lebar, tinggi);
    return kanvas;
}

function pakai(): void {
    const img = gambar.value;
    if (img === null || ruang.value === null || isMemproses.value) return;
    isMemproses.value = true;
    const selesai = (foto: Blob | null): void => {
        isMemproses.value = false;
        if (foto) emit('selesai', foto);
    };
    kanvasPotongan(img, ruang.value).toBlob(selesai, 'image/jpeg', 0.85);
}
</script>

<template>
    <div class="space-y-3">
        <p class="text-sm">Geser foto agar wajah berada di dalam bingkai, lalu atur perbesaran.</p>
        <div
            class="relative touch-none overflow-hidden rounded border-2 border-teal-700 bg-gray-100"
            :style="{ width: `${BINGKAI.lebar}px`, height: `${BINGKAI.tinggi}px` }"
            data-testid="bingkai-foto"
            @pointerdown="mulaiSeret"
            @pointermove="geser"
            @pointerup="seret = null"
        >
            <img
                ref="gambar"
                :src="props.sumber"
                alt="Foto yang sedang di-crop"
                class="absolute max-w-none select-none"
                :style="gaya"
                draggable="false"
                @load="siapkan"
            />
        </div>
        <label class="flex items-center gap-2 text-sm">
            Perbesar
            <input
                type="range"
                min="1"
                :max="ZOOM_MAKS"
                step="0.05"
                :value="posisi.zoom"
                @input="perbesar"
            />
        </label>
        <div class="flex gap-3">
            <!-- Aktif setelah gambar termuat: sebelum itu belum ada ukuran untuk di-crop. -->
            <button
                type="button"
                class="rounded bg-teal-700 px-3 py-1 text-white disabled:opacity-50"
                :disabled="ruang === null || isMemproses"
                @click="pakai"
            >
                Pakai foto
            </button>
            <button type="button" class="rounded border px-3 py-1" @click="emit('batal')">
                Batal
            </button>
            <p v-if="isMemproses" aria-live="polite" class="text-sm">Memproses foto…</p>
        </div>
    </div>
</template>
