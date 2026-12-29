<script setup lang="ts">
import { IsianPilihan, type Pilihan } from '@baitul-mustaqin/ui';
import { computed, ref, watch } from 'vue';

// LAP-02, D-34: satu atau lebih kab/kota. Pilihan berasal dari server sesuai cakupan pengguna.
const props = defineProps<{ pilihan: Pilihan[] }>();
const terpilih = defineModel<string[]>({ required: true });

const baru = ref('');
const sisa = computed(() => props.pilihan.filter((satu) => !terpilih.value.includes(satu.kode)));
const namaTerpilih = computed(() =>
    terpilih.value.map(
        (kode) => props.pilihan.find((satu) => satu.kode === kode) ?? { kode, nama: kode },
    ),
);

watch(baru, (kode) => {
    if (kode === '') return;
    terpilih.value = [...terpilih.value, kode];
    baru.value = '';
});

function hapus(kode: string): void {
    terpilih.value = terpilih.value.filter((satu) => satu !== kode);
}
</script>

<template>
    <div class="space-y-2">
        <IsianPilihan
            v-model="baru"
            label="Tambah kab/kota"
            kosong="Pilih kab/kota"
            :pilihan="sisa"
        />
        <ul
            v-if="namaTerpilih.length > 0"
            class="flex flex-wrap gap-2"
            aria-label="Kab/kota terpilih"
        >
            <li v-for="satu in namaTerpilih" :key="satu.kode" class="label-status label-baik">
                {{ satu.nama }}
                <button type="button" class="tautan" @click="hapus(satu.kode)">
                    Hapus<span class="sr-only"> {{ satu.nama }}</span>
                </button>
            </li>
        </ul>
        <p v-else class="teks-redup">Belum ada kab/kota dipilih.</p>
    </div>
</template>
