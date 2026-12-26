<script setup lang="ts">
import { IsianTanggal } from '@baitul-mustaqin/ui';
import { useId } from 'vue';
import { type IsianPeriode, namaBulan } from './periode';

// D-33: pilih minggu (tanggal mana saja di minggu itu) atau bulan laporan.
const periode = defineModel<IsianPeriode>({ required: true });
const id = useId();
</script>

<template>
    <fieldset class="space-y-3">
        <legend class="label-isian">Periode</legend>
        <div class="flex gap-4">
            <label><input v-model="periode.jenis" type="radio" value="mingguan" /> Mingguan</label>
            <label><input v-model="periode.jenis" type="radio" value="bulanan" /> Bulanan</label>
        </div>
        <IsianTanggal
            v-if="periode.jenis === 'mingguan'"
            v-model="periode.tanggal"
            label="Tanggal dalam minggu itu"
        />
        <div v-else class="flex flex-wrap items-end gap-3">
            <div class="flex flex-col gap-1 font-semibold">
                <label :for="`${id}-bulan`">Bulan</label>
                <select :id="`${id}-bulan`" v-model.number="periode.bulan" class="isian">
                    <option v-for="(nama, indeks) in namaBulan" :key="nama" :value="indeks + 1">
                        {{ nama }}
                    </option>
                </select>
            </div>
            <div class="flex flex-col gap-1 font-semibold">
                <label :for="`${id}-tahun`">Tahun</label>
                <input
                    :id="`${id}-tahun`"
                    v-model.number="periode.tahun"
                    type="number"
                    min="2017"
                    class="isian w-28"
                />
            </div>
        </div>
    </fieldset>
</template>
