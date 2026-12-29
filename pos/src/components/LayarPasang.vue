<script setup lang="ts">
// Pemasangan perangkat (D-93): alamat server dan token perangkat dari web. Token diperiksa ke
// server lebih dulu, disimpan di Windows Credential Manager, lalu semua data ditarik.
import { ref } from 'vue';
import { pasangPerangkat, pesanDari } from '../lib/perintah';

const emit = defineEmits<{ terpasang: [] }>();

const alamatServer = ref('https://');
const token = ref('');
const galat = ref('');
const sibuk = ref(false);

async function pasang(): Promise<void> {
    if (sibuk.value) return;
    sibuk.value = true;
    galat.value = '';
    try {
        await pasangPerangkat(alamatServer.value, token.value);
        token.value = '';
        emit('terpasang');
    } catch (kesalahan) {
        galat.value = pesanDari(kesalahan, 'Perangkat gagal dipasang.');
    } finally {
        sibuk.value = false;
    }
}
</script>

<template>
    <section class="mx-auto flex max-w-lg flex-col gap-6" aria-labelledby="judul-pasang">
        <h2 id="judul-pasang" class="judul-halaman">Pasang perangkat</h2>
        <p class="teks-redup">
            Buat token perangkat di web (Perangkat pos), lalu isi alamat server dan tokennya di
            sini. Penarikan data pertama bisa memakan beberapa menit.
        </p>
        <form class="flex flex-col gap-4" @submit.prevent="pasang">
            <div class="flex flex-col gap-1 font-semibold">
                <label for="alamat-server">Alamat server</label>
                <input
                    id="alamat-server"
                    v-model="alamatServer"
                    class="isian"
                    type="url"
                    autocomplete="off"
                    required
                />
            </div>
            <div class="flex flex-col gap-1 font-semibold">
                <label for="token-perangkat">Token perangkat</label>
                <input
                    id="token-perangkat"
                    v-model="token"
                    class="isian"
                    type="password"
                    autocomplete="off"
                    required
                />
            </div>
            <p v-if="galat" class="pesan-galat" role="alert">{{ galat }}</p>
            <p v-if="sibuk" role="status">Memeriksa token dan menarik data…</p>
            <button type="submit" class="tombol tombol-utama" :disabled="sibuk">Pasang</button>
        </form>
    </section>
</template>
