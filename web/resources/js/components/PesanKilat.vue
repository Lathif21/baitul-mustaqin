<script setup lang="ts">
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

type PropsBersama = {
    status?: string | null;
    galat?: string | null;
};

const halaman = usePage<PropsBersama>();
const status = computed(() => halaman.props.status);
const galat = computed(() => halaman.props.galat);
</script>

<template>
    <p v-if="status" role="status" class="rounded border border-teal-700 bg-teal-50 px-3 py-2">
        {{ status }}
    </p>
    <p v-if="galat" role="alert" class="rounded border border-red-700 bg-red-50 px-3 py-2">
        {{ galat }}
    </p>
</template>
