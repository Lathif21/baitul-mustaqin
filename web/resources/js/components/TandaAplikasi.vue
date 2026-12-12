<script setup lang="ts">
import { Landmark } from 'lucide-vue-next';

// Logo sementara dan nama aplikasi, dipakai di menu samping dan halaman masuk.
</script>

<template>
    <span class="flex items-center gap-3">
        <span class="flex size-11 items-center justify-center rounded-xl bg-utama text-white">
            <Landmark :size="24" aria-hidden="true" />
        </span>
        <span class="flex flex-col leading-tight">
            <span class="text-lg font-extrabold text-teks">Baitul Mustaqin</span>
            <span class="teks-redup text-base">Administrasi santri</span>
        </span>
    </span>
</template>
