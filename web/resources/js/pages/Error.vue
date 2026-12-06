<script setup lang="ts">
defineProps<{ status: number }>();
</script>

<template>
    <main class="mx-auto max-w-xl p-8">
        <h1 class="text-2xl font-semibold">Terjadi kesalahan ({{ status }})</h1>
    </main>
</template>
