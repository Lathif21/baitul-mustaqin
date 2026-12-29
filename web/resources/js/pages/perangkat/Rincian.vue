<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { formatTanggalWaktu } from '@baitul-mustaqin/ui';
import { ref } from 'vue';
import type { Perangkat } from '../../features/perangkat/perangkat';
import LayoutUtama from '../../layouts/LayoutUtama.vue';

// AUTH-05, D-76: token baru hanya ada di halaman ini sekali, sesudah didaftarkan atau dibuat
// ulang. Mencabut token menghentikan sinkron sampai token baru dibuat.
const props = defineProps<{ perangkat: Perangkat; tokenBaru: string | null }>();

const tersalin = ref(false);

async function salinToken(): Promise<void> {
    if (props.tokenBaru === null) return;
    await navigator.clipboard.writeText(props.tokenBaru);
    tersalin.value = true;
}

function cabutToken(): void {
    if (!window.confirm('Cabut token? Perangkat ini berhenti sinkron sampai token baru dibuat.')) {
        return;
    }
    router.post(`/perangkat/${props.perangkat.id}/cabut-token`);
}

function buatTokenBaru(): void {
    if (!window.confirm('Buat token baru? Token lama langsung tidak berlaku.')) return;
    router.post(`/perangkat/${props.perangkat.id}/token-baru`);
}
</script>

<template>
    <Head title="Rincian perangkat" />
    <LayoutUtama>
        <Link href="/perangkat" class="tautan">Kembali ke daftar perangkat</Link>
        <h1 class="judul-halaman">{{ perangkat.nama }}</h1>
        <section v-if="tokenBaru" class="max-w-xl space-y-2" aria-labelledby="judul-token">
            <h2 id="judul-token" class="judul-bagian">Token baru</h2>
            <p>
                Masukkan token ini di aplikasi pos. Token hanya tampil sekali; bila hilang, buat
                token baru.
            </p>
            <div class="flex gap-2">
                <label for="token" class="sr-only">Token sinkron</label>
                <input
                    id="token"
                    :value="tokenBaru"
                    readonly
                    class="isian w-full font-mono"
                    @focus="($event.target as HTMLInputElement).select()"
                />
                <button type="button" class="tombol tombol-garis" @click="salinToken">
                    {{ tersalin ? 'Tersalin' : 'Salin' }}
                </button>
            </div>
        </section>
        <dl class="grid max-w-xl grid-cols-[auto_1fr] gap-x-6 gap-y-2">
            <dt class="teks-redup">Terakhir sinkron</dt>
            <dd>
                {{
                    perangkat.terakhirSinkronAt
                        ? formatTanggalWaktu(perangkat.terakhirSinkronAt)
                        : 'Belum pernah'
                }}
            </dd>
            <dt class="teks-redup">Token</dt>
            <dd>{{ perangkat.isTokenDicabut ? 'Dicabut' : 'Aktif' }}</dd>
        </dl>
        <div class="flex gap-3">
            <button
                v-if="!perangkat.isTokenDicabut"
                type="button"
                class="tombol tombol-garis"
                @click="cabutToken"
            >
                Cabut token
            </button>
            <button type="button" class="tombol tombol-garis" @click="buatTokenBaru">
                Buat token baru
            </button>
        </div>
    </LayoutUtama>
</template>
