<script setup lang="ts">
defineProps<{
    id: string;
    label: string;
    galat?: string;
    jenis?: 'text' | 'password';
    autocomplete?: string;
}>();

const nilai = defineModel<string>({ required: true });
</script>

<template>
    <div>
        <label :for="id" class="block text-sm font-medium">{{ label }}</label>
        <input
            :id="id"
            v-model="nilai"
            :type="jenis ?? 'text'"
            :autocomplete="autocomplete"
            class="mt-1 w-full rounded border px-3 py-2"
            :aria-invalid="galat ? 'true' : undefined"
            :aria-describedby="`${id}-galat`"
        />
        <p v-if="galat" :id="`${id}-galat`" class="mt-1 text-sm text-red-700">{{ galat }}</p>
    </div>
</template>
