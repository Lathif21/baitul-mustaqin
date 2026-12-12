<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from 'vue';
import AmbilKamera from './AmbilKamera.vue';
import PotongFoto from './PotongFoto.vue';

// Foto santri dari file atau kamera (FOTO-01), selalu lewat crop 3:4 (FOTO-02).
defineProps<{ galat?: string }>();
const foto = defineModel<Blob | null>({ required: true });

type Langkah = 'pilih' | 'kamera' | 'potong';
const langkah = ref<Langkah>('pilih');
const sumber = ref('');
const pratinjau = ref('');

function gantiUrl(lama: string, baru: Blob | null): string {
    if (lama) URL.revokeObjectURL(lama);
    return baru ? URL.createObjectURL(baru) : '';
}

function potong(gambar: Blob): void {
    sumber.value = gantiUrl(sumber.value, gambar);
    langkah.value = 'potong';
}

function pilihFile(event: Event): void {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    input.value = '';
    if (file) potong(file);
}

function selesai(hasil: Blob): void {
    foto.value = hasil;
    langkah.value = 'pilih';
}

watch(foto, (baru) => (pratinjau.value = gantiUrl(pratinjau.value, baru)));
onBeforeUnmount(() => [sumber.value, pratinjau.value].forEach((url) => gantiUrl(url, null)));
</script>

<template>
    <fieldset class="space-y-2" :aria-describedby="galat ? 'foto-galat' : undefined">
        <legend class="label-isian">Foto santri (3:4)</legend>
        <PotongFoto
            v-if="langkah === 'potong'"
            :sumber="sumber"
            @selesai="selesai"
            @batal="langkah = 'pilih'"
        />
        <AmbilKamera v-else-if="langkah === 'kamera'" @jepret="potong" @batal="langkah = 'pilih'" />
        <div v-else class="flex flex-wrap items-center gap-3">
            <img
                v-if="pratinjau"
                :src="pratinjau"
                alt="Foto santri terpilih"
                class="h-32 w-24 rounded border object-cover"
            />
            <label class="tombol tombol-garis tombol-kecil">
                Pilih file
                <input
                    type="file"
                    accept="image/jpeg,image/png"
                    class="sr-only"
                    @change="pilihFile"
                />
            </label>
            <button
                type="button"
                class="tombol tombol-garis tombol-kecil"
                @click="langkah = 'kamera'"
            >
                Ambil dari kamera
            </button>
        </div>
        <p v-if="galat" id="foto-galat" class="pesan-galat">{{ galat }}</p>
    </fieldset>
</template>
