<script setup lang="ts">
import { computed } from 'vue';
import { NAMA_BULAN_PENDEK, formatAngka, persenBatang } from './ringkasan';

// Grafik batang santri baru per bulan dalam satu tahun (D-68). Setiap batang memuat angkanya,
// jadi jumlah tidak dibaca dari tinggi atau warna saja; tabel tersembunyi untuk pembaca layar.
const props = defineProps<{ tahun: number; pilihanTahun: number[]; perBulan: number[] }>();
const emit = defineEmits<{ pilihTahun: [tahun: number] }>();

const terbesar = computed(() => Math.max(0, ...props.perBulan));
const jumlahSetahun = computed(() => props.perBulan.reduce((a, b) => a + b, 0));

function pilih(event: Event): void {
    emit('pilihTahun', Number((event.target as HTMLSelectElement).value));
}
</script>

<template>
    <section class="kartu space-y-5" aria-labelledby="judul-grafik">
        <div class="flex flex-wrap items-end justify-between gap-4">
            <div>
                <h2 id="judul-grafik" class="judul-bagian">Pendaftaran santri baru</h2>
                <p class="teks-redup text-base">
                    {{ formatAngka(jumlahSetahun) }} santri baru sepanjang {{ tahun }}
                </p>
            </div>
            <div class="flex items-center gap-2">
                <label for="tahun-grafik" class="font-bold">Tahun</label>
                <select id="tahun-grafik" class="isian w-auto" :value="tahun" @change="pilih">
                    <option v-for="pilihan in pilihanTahun" :key="pilihan" :value="pilihan">
                        {{ pilihan }}
                    </option>
                </select>
            </div>
        </div>
        <div class="flex h-56 items-end gap-0.5 sm:gap-2" aria-hidden="true">
            <div
                v-for="(jumlah, indeks) in perBulan"
                :key="indeks"
                class="flex h-full flex-1 flex-col items-center justify-end gap-1"
            >
                <span class="text-xs font-bold sm:text-sm">{{
                    jumlah > 0 ? formatAngka(jumlah) : ''
                }}</span>
                <span
                    class="w-full max-w-10 rounded-t-lg bg-utama"
                    :style="{ height: `${persenBatang(jumlah, terbesar)}%` }"
                />
                <span class="text-xs text-redup sm:text-sm">{{ NAMA_BULAN_PENDEK[indeks] }}</span>
            </div>
        </div>
        <table class="sr-only">
            <caption>
                Santri baru per bulan tahun
                {{ tahun }}
            </caption>
            <tr v-for="(jumlah, indeks) in perBulan" :key="indeks">
                <th scope="row">{{ NAMA_BULAN_PENDEK[indeks] }}</th>
                <td>{{ jumlah }}</td>
            </tr>
        </table>
    </section>
</template>
