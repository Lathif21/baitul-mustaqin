<script setup lang="ts">
import { computed, nextTick, ref, useId, useTemplateRef } from 'vue';
import { geserAktif, kelompokkan, saringPilihan, type Pilihan } from './pilihan';

// Dropdown dengan kotak cari untuk daftar panjang seperti wilayah (WIL-02). Nilai v-model berupa
// kode pilihan, atau string kosong bila belum dipilih. Bisa dipakai penuh dengan keyboard:
// panah bawah membuka, ketik untuk mencari, panah atas/bawah memilih, Enter memakai, Esc menutup.
const props = defineProps<{
    label: string;
    kosong: string;
    pilihan: Pilihan[];
    disabled?: boolean;
}>();
const kode = defineModel<string>({ required: true });

const id = useId();
const terbuka = ref(false);
const kata = ref('');
const aktif = ref(-1);
const akar = useTemplateRef<HTMLDivElement>('akar');
const tombol = useTemplateRef<HTMLButtonElement>('tombol');
const kotakCari = useTemplateRef<HTMLInputElement>('kotakCari');
const daftar = useTemplateRef<HTMLUListElement>('daftar');

const tersaring = computed(() => saringPilihan(props.pilihan, kata.value));
const kelompok = computed(() => kelompokkan(tersaring.value));
const kodeAktif = computed(() => tersaring.value[aktif.value]?.kode);
const namaTerpilih = computed(() => props.pilihan.find((satu) => satu.kode === kode.value)?.nama);

function idPilihan(kodePilihan: string): string {
    return `${id}-pilihan-${kodePilihan}`;
}

async function buka(): Promise<void> {
    kata.value = '';
    aktif.value = props.pilihan.findIndex((satu) => satu.kode === kode.value);
    terbuka.value = true;
    await nextTick();
    kotakCari.value?.focus();
    gulirKeAktif();
}

function tutup(): void {
    terbuka.value = false;
}

function tutupDanKembali(): void {
    tutup();
    tombol.value?.focus();
}

/** Memilih kode yang sudah terpilih tidak memancarkan perubahan, seperti `<select>` bawaan. */
function pilih(satu: Pilihan): void {
    if (satu.kode !== kode.value) kode.value = satu.kode;
    tutupDanKembali();
}

function pilihYangAktif(): void {
    const satu = tersaring.value[aktif.value];
    if (satu !== undefined) pilih(satu);
}

/** Setiap kata baru menunjuk hasil pertama, agar Enter langsung memakainya. */
function cari(): void {
    aktif.value = tersaring.value.length > 0 ? 0 : -1;
}

function geser(arah: 1 | -1): void {
    aktif.value = geserAktif(aktif.value, arah, tersaring.value.length);
    gulirKeAktif();
}

function gulirKeAktif(): void {
    void nextTick(() =>
        daftar.value?.querySelector('[data-aktif]')?.scrollIntoView({ block: 'nearest' }),
    );
}

/** Panel tertutup saat fokus pindah ke luar komponen, misalnya dengan Tab. */
function tinggalkan(event: FocusEvent): void {
    const tujuan = event.relatedTarget;
    if (!(tujuan instanceof Node) || !akar.value?.contains(tujuan)) tutup();
}
</script>

<template>
    <div ref="akar" class="relative flex flex-col gap-1 font-semibold" @focusout="tinggalkan">
        <label :for="id">{{ props.label }}</label>
        <button
            :id="id"
            ref="tombol"
            type="button"
            aria-haspopup="listbox"
            :aria-expanded="terbuka"
            :disabled="props.disabled"
            class="isian flex w-full cursor-pointer items-center justify-between gap-2 text-left disabled:cursor-not-allowed disabled:opacity-60"
            @click="terbuka ? tutup() : buka()"
            @keydown.down.prevent="buka"
        >
            <span :class="{ 'text-redup': namaTerpilih === undefined }">
                {{ namaTerpilih ?? props.kosong }}
            </span>
            <svg
                xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 24 24"
                width="18"
                height="18"
                fill="none"
                stroke="currentColor"
                stroke-width="2.5"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
            >
                <path d="m6 9 6 6 6-6" />
            </svg>
        </button>
        <div
            v-if="terbuka"
            class="absolute top-full z-20 mt-1 w-full rounded-xl border-[1.5px] border-garis-tegas bg-white p-2 font-normal shadow-lg"
        >
            <input
                ref="kotakCari"
                v-model="kata"
                type="search"
                role="combobox"
                autocomplete="off"
                placeholder="Cari…"
                aria-autocomplete="list"
                aria-expanded="true"
                :aria-label="`Cari ${props.label.toLowerCase()}`"
                :aria-controls="`${id}-daftar`"
                :aria-activedescendant="kodeAktif === undefined ? undefined : idPilihan(kodeAktif)"
                class="isian w-full"
                @input="cari"
                @keydown.down.prevent="geser(1)"
                @keydown.up.prevent="geser(-1)"
                @keydown.enter.prevent="pilihYangAktif"
                @keydown.escape.prevent="tutupDanKembali"
            />
            <ul
                :id="`${id}-daftar`"
                ref="daftar"
                role="listbox"
                class="mt-2 max-h-72 overflow-y-auto"
            >
                <template v-for="(satu, urutan) in kelompok" :key="urutan">
                    <li
                        v-if="satu.judul !== null"
                        role="presentation"
                        class="px-3 pt-2 text-sm font-bold text-redup"
                    >
                        {{ satu.judul }}
                    </li>
                    <li
                        v-for="pilihan in satu.pilihan"
                        :id="idPilihan(pilihan.kode)"
                        :key="pilihan.kode"
                        role="option"
                        :aria-selected="pilihan.kode === kode"
                        :data-aktif="pilihan.kode === kodeAktif || undefined"
                        class="cursor-pointer rounded-lg px-3 py-2 hover:bg-utama-muda aria-selected:font-bold"
                        :class="{ 'bg-utama-muda': pilihan.kode === kodeAktif }"
                        @mousedown.prevent
                        @click="pilih(pilihan)"
                    >
                        {{ pilihan.nama }}
                    </li>
                </template>
            </ul>
            <p v-if="tersaring.length === 0" class="px-3 py-2 text-redup">Tidak ada yang cocok.</p>
        </div>
    </div>
</template>
