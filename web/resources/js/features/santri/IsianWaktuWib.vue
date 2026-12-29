<script setup lang="ts">
import { computed, ref, useId, watch } from 'vue';
import { IsianTanggal } from '@baitul-mustaqin/ui';

// KED-04: isian tanggal (DD-MM-YYYY) dan jam (HH:mm, 24 jam) dalam WIB. Nilai v-model berupa
// "YYYY-MM-DDTHH:mm" untuk server; galat dari server tampil di bawahnya.
const props = defineProps<{ label: string; galat?: string }>();
const nilai = defineModel<string>({ required: true });

const id = useId();
const [tanggalAwal = '', jamAwal = ''] = nilai.value.split('T');
const tanggal = ref(tanggalAwal);
const jam = ref(jamAwal);
const galatId = computed(() => (props.galat ? `${id}-galat` : undefined));

watch([tanggal, jam], ([tanggalBaru, jamBaru]) => {
    nilai.value = tanggalBaru === '' && jamBaru === '' ? '' : `${tanggalBaru}T${jamBaru}`;
});
</script>

<template>
    <fieldset class="space-y-2">
        <legend class="label-isian">{{ label }}</legend>
        <div class="flex flex-wrap items-end gap-4">
            <IsianTanggal v-model="tanggal" :label="`Tanggal ${label.toLowerCase()}`" />
            <div class="flex flex-col gap-1 font-semibold">
                <label :for="id">Jam (WIB)</label>
                <input
                    :id="id"
                    v-model="jam"
                    type="text"
                    inputmode="numeric"
                    maxlength="5"
                    placeholder="HH:MM"
                    class="isian w-28"
                    :aria-invalid="galat ? 'true' : undefined"
                    :aria-describedby="galatId"
                />
            </div>
        </div>
        <p v-if="galat" :id="galatId" class="pesan-galat">{{ galat }}</p>
    </fieldset>
</template>
