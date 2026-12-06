<script setup lang="ts">
import { Head, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import LayoutUtama from '../layouts/LayoutUtama.vue';
import type { PropsBersama } from '../lib/props-bersama';

const halaman = usePage<PropsBersama>();
const namaTampilan = computed(() => halaman.props.pengguna?.namaTampilan);
</script>

<template>
    <Head title="Beranda" />
    <LayoutUtama>
        <h1 class="text-2xl font-semibold">Beranda</h1>
        <p class="text-gray-600">Selamat datang, {{ namaTampilan }}.</p>
    </LayoutUtama>
</template>
