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
        <label :for="id" class="label-isian">{{ label }}</label>
        <input
            :id="id"
            v-model="nilai"
            :type="jenis ?? 'text'"
            :autocomplete="autocomplete"
            class="isian mt-1 w-full"
            :aria-invalid="galat ? 'true' : undefined"
            :aria-describedby="`${id}-galat`"
        />
        <p v-if="galat" :id="`${id}-galat`" class="pesan-galat">{{ galat }}</p>
    </div>
</template>
