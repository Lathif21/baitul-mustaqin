<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import type { PropsBersama } from '../lib/props-bersama';

const halaman = usePage<PropsBersama>();
const status = computed(() => halaman.props.status);
const galat = computed(() => halaman.props.galat);
</script>

<template>
    <p v-if="status" role="status" class="kotak-info">
        {{ status }}
    </p>
    <p v-if="galat" role="alert" class="kotak-galat">
        {{ galat }}
    </p>
</template>
