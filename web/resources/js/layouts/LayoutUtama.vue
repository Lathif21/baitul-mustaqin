<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import { LogOut, Menu, X } from 'lucide-vue-next';
import { computed, ref, watch } from 'vue';
import MenuUtama from '../components/MenuUtama.vue';
import PesanKilat from '../components/PesanKilat.vue';
import TandaAplikasi from '../components/TandaAplikasi.vue';
import type { PropsBersama } from '../lib/props-bersama';

// Kerangka halaman setelah login (UI-01, UI-02): menu samping sesuai role, pengguna, dan keluar.
// Di layar kecil menu disembunyikan di balik tombol "Menu".
const halaman = usePage<PropsBersama>();
const pengguna = computed(() => halaman.props.pengguna);
const inisial = computed(() => buatInisial(pengguna.value?.namaTampilan ?? ''));
const isMenuTerbuka = ref(false);

watch(
    () => halaman.url,
    () => (isMenuTerbuka.value = false),
);

function buatInisial(nama: string): string {
    const kata = nama.trim().split(/\s+/).filter(Boolean);
    return kata
        .slice(0, 2)
        .map((satu) => satu[0]?.toUpperCase() ?? '')
        .join('');
}

function keluar(): void {
    router.post('/keluar');
}
</script>

<template>
    <div class="min-h-screen lg:flex">
        <aside
            class="flex flex-col gap-6 border-b border-garis bg-white px-4 py-4 lg:sticky lg:top-0 lg:h-screen lg:self-start lg:overflow-y-auto lg:w-72 lg:shrink-0 lg:border-r lg:border-b-0 lg:py-6"
        >
            <div class="flex items-center justify-between gap-3">
                <Link href="/" class="rounded-xl px-2 no-underline">
                    <TandaAplikasi />
                </Link>
                <button
                    type="button"
                    class="tombol tombol-garis tombol-kecil lg:hidden"
                    :aria-expanded="isMenuTerbuka"
                    aria-controls="menu-samping"
                    @click="isMenuTerbuka = !isMenuTerbuka"
                >
                    <X v-if="isMenuTerbuka" :size="20" aria-hidden="true" />
                    <Menu v-else :size="20" aria-hidden="true" />
                    Menu
                </button>
            </div>
            <div
                id="menu-samping"
                class="flex-1 flex-col gap-6 lg:flex"
                :class="isMenuTerbuka ? 'flex' : 'hidden'"
            >
                <MenuUtama
                    :url="halaman.url"
                    :is-admin="pengguna?.isAdmin ?? false"
                    :perlu-ditinjau="halaman.props.perluDitinjau ?? 0"
                />
                <div class="mt-auto flex flex-col gap-3 rounded-2xl bg-latar p-4">
                    <div class="flex items-center gap-3">
                        <span
                            class="flex size-11 shrink-0 items-center justify-center rounded-full bg-utama-muda font-bold text-utama-gelap"
                            aria-hidden="true"
                            >{{ inisial }}</span
                        >
                        <div class="flex min-w-0 flex-col leading-snug">
                            <span class="truncate font-semibold">{{ pengguna?.namaTampilan }}</span>
                            <span class="teks-redup text-base">{{
                                pengguna?.isAdmin ? 'Admin' : 'DPD'
                            }}</span>
                        </div>
                    </div>
                    <button type="button" class="tombol tombol-garis tombol-kecil" @click="keluar">
                        <LogOut :size="20" aria-hidden="true" />
                        Keluar
                    </button>
                </div>
            </div>
        </aside>
        <main class="mx-auto w-full max-w-6xl min-w-0 space-y-6 px-4 py-6 sm:px-8 lg:py-8">
            <PesanKilat />
            <slot />
        </main>
    </div>
</template>
