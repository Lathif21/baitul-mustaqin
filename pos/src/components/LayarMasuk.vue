<script setup lang="ts">
// Login Admin di pos (AUTH-06, OP-13). Tanpa jaringan, akun yang login online di perangkat ini
// dalam 7 hari terakhir tetap bisa masuk; 5 kali gagal mengunci 15 menit.
import { ref } from 'vue';
import { masuk, pesanDari, type InfoSesi } from '../lib/perintah';

const emit = defineEmits<{ masuk: [sesi: InfoSesi] }>();

const username = ref('');
const password = ref('');
const galat = ref('');
const sibuk = ref(false);

async function kirim(): Promise<void> {
    if (sibuk.value) return;
    sibuk.value = true;
    galat.value = '';
    try {
        const sesi = await masuk(username.value, password.value);
        emit('masuk', sesi);
    } catch (kesalahan) {
        galat.value = pesanDari(kesalahan, 'Login gagal.');
    } finally {
        password.value = '';
        sibuk.value = false;
    }
}
</script>

<template>
    <section class="mx-auto flex w-full max-w-sm flex-col gap-6" aria-labelledby="judul-masuk">
        <h2 id="judul-masuk" class="judul-halaman">Masuk</h2>
        <form class="flex flex-col gap-4" @submit.prevent="kirim">
            <div class="flex flex-col gap-1 font-semibold">
                <label for="username">Username</label>
                <input
                    id="username"
                    v-model="username"
                    class="isian"
                    autocomplete="username"
                    required
                />
            </div>
            <div class="flex flex-col gap-1 font-semibold">
                <label for="password">Password</label>
                <input
                    id="password"
                    v-model="password"
                    class="isian"
                    type="password"
                    autocomplete="current-password"
                    required
                />
            </div>
            <p v-if="galat" class="pesan-galat" role="alert">{{ galat }}</p>
            <button type="submit" class="tombol tombol-utama" :disabled="sibuk">Masuk</button>
        </form>
    </section>
</template>
