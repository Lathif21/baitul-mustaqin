<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import {
    Archive,
    BadgeCheck,
    BedDouble,
    CopyCheck,
    ClipboardCheck,
    FileSpreadsheet,
    FileUp,
    House,
    KeyRound,
    ListChecks,
    Search,
    Smartphone,
    Tags,
    UserPlus,
    Users,
    type LucideIcon,
} from 'lucide-vue-next';
import { computed } from 'vue';

// Menu utama sesuai role (UI-02). Menu aktif: alamat menu terpanjang yang cocok dengan URL,
// supaya /santri/cari menandai "Cari santri", bukan "Daftar santri".
// "Aksi pos ditolak" membawa jumlah aksi yang perlu ditinjau (OFF-02, D-83).
const props = defineProps<{ url: string; isAdmin: boolean; perluDitinjau: number }>();

interface ItemMenu {
    label: string;
    href: string;
    ikon: LucideIcon;
}

const menuSemua: ItemMenu[] = [
    { label: 'Beranda', href: '/', ikon: House },
    { label: 'Daftar santri', href: '/santri', ikon: Users },
    { label: 'Cari santri', href: '/santri/cari', ikon: Search },
    { label: 'Daftarkan santri', href: '/santri/baru', ikon: UserPlus },
    { label: 'Izin', href: '/izin', ikon: BadgeCheck },
    { label: 'Calon duplikat', href: '/santri/duplikat', ikon: CopyCheck },
    { label: 'Aksi pos ditolak', href: '/aksi-pos', ikon: ClipboardCheck },
    { label: 'Laporan', href: '/laporan', ikon: FileSpreadsheet },
];

const menuAdmin: ItemMenu[] = [
    { label: 'Kelola akun', href: '/akun', ikon: KeyRound },
    { label: 'Log aktivitas', href: '/log', ikon: ListChecks },
    { label: 'Impor data lama', href: '/impor', ikon: FileUp },
    { label: 'Perangkat pos', href: '/perangkat', ikon: Smartphone },
    { label: 'Kamar', href: '/kamar', ikon: BedDouble },
    { label: 'Loker', href: '/loker', ikon: Archive },
    { label: 'Jenis barang', href: '/jenis-barang', ikon: Tags },
];

const hrefAktif = computed(() => {
    const path = props.url.split('?')[0] ?? '/';
    const cocok = [...menuSemua, ...menuAdmin]
        .map((item) => item.href)
        .filter((href) => (href === '/' ? path === '/' : path.startsWith(href)));
    return cocok.sort((a, b) => b.length - a.length)[0];
});
</script>

<template>
    <nav aria-label="Menu utama" class="flex flex-col gap-1">
        <Link
            v-for="item in menuSemua"
            :key="item.href"
            :href="item.href"
            class="item-menu"
            :aria-current="item.href === hrefAktif ? 'page' : undefined"
        >
            <component :is="item.ikon" :size="22" aria-hidden="true" />
            {{ item.label }}
            <span
                v-if="item.href === '/aksi-pos' && perluDitinjau > 0"
                class="lencana-jumlah ml-auto"
                >{{ perluDitinjau }}<span class="sr-only"> perlu ditinjau</span></span
            >
        </Link>
        <template v-if="isAdmin">
            <span class="teks-redup mx-4 mt-4 mb-1 text-sm font-bold tracking-wider uppercase">
                Admin
            </span>
            <Link
                v-for="item in menuAdmin"
                :key="item.href"
                :href="item.href"
                class="item-menu"
                :aria-current="item.href === hrefAktif ? 'page' : undefined"
            >
                <component :is="item.ikon" :size="22" aria-hidden="true" />
                {{ item.label }}
            </Link>
        </template>
    </nav>
</template>

<style scoped>
@reference '../../css/app.css';

.item-menu {
    @apply flex min-h-12 items-center gap-3 rounded-xl px-4 font-medium text-teks no-underline hover:bg-latar;
}

.lencana-jumlah {
    @apply min-w-7 rounded-full bg-peringatan px-2 text-center text-sm font-bold text-white;
}

.item-menu[aria-current='page'] {
    @apply bg-utama font-bold text-white hover:bg-utama-gelap;
}
</style>
