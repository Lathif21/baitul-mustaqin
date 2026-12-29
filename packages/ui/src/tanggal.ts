// Satu-satunya formatter tanggal dan waktu untuk web dan pos (UI-02): tanggal DD-MM-YYYY, jam 24
// HH:mm, zona WIB. Server mengirim waktu dalam UTC (ISO 8601) dan tanggal kalender sebagai
// YYYY-MM-DD.

// WIB tidak memakai musim panas, jadi selisihnya tetap +07.00 di semua perangkat.
const SELISIH_WIB_MS = 7 * 60 * 60 * 1000;

const NAMA_HARI = ['Minggu', 'Senin', 'Selasa', 'Rabu', 'Kamis', 'Jumat', 'Sabtu'] as const;

const POLA_ISIAN = /^(\d{2})-(\d{2})-(\d{4})$/;

export type HasilBacaTanggal = { sah: true; iso: string } | { sah: false };

function duaDigit(angka: number): string {
    return String(angka).padStart(2, '0');
}

/** Jam dinding WIB untuk sebuah waktu, dibaca lewat getter UTC. */
function jamWib(waktu: string): Date {
    return new Date(new Date(waktu).getTime() + SELISIH_WIB_MS);
}

/** Tanggal kalender (YYYY-MM-DD), misalnya tanggal lahir; tidak digeser zona. */
export function formatTanggal(tanggal: string): string {
    const [tahun, bulan, hari] = tanggal.split('-');
    return `${hari}-${bulan}-${tahun}`;
}

export function formatWaktu(waktu: string): string {
    const wib = jamWib(waktu);
    return `${duaDigit(wib.getUTCHours())}:${duaDigit(wib.getUTCMinutes())} WIB`;
}

export function formatTanggalWaktu(waktu: string): string {
    return `${tanggalWib(waktu)} ${formatWaktu(waktu)}`;
}

/** Lama tinggal yang dihitung server, jam dibulatkan ke bawah (SAN-05). */
export type Lama = { hari: number; jam: number };

/** Misalnya "3 hari 4 jam"; bagian yang nol dilewati. */
export function formatLama(lama: Lama): string {
    const bagian = [
        lama.hari > 0 ? `${lama.hari} hari` : '',
        lama.jam > 0 ? `${lama.jam} jam` : '',
    ].filter(Boolean);
    return bagian.join(' ') || 'kurang dari 1 jam';
}

/** Nama hari dan tanggal WIB, misalnya "Sabtu, 12-12-2026". */
export function formatHariTanggal(waktu: string): string {
    return `${NAMA_HARI[jamWib(waktu).getUTCDay()]}, ${tanggalWib(waktu)}`;
}

/** Tanggal (YYYY-MM-DD) dan jam (HH:mm) WIB sebuah waktu, untuk mengisi formulir koreksi. */
export function tanggalJamWib(waktu: string): { tanggal: string; jam: string } {
    const wib = jamWib(waktu);
    const bulan = duaDigit(wib.getUTCMonth() + 1);
    return {
        tanggal: `${wib.getUTCFullYear()}-${bulan}-${duaDigit(wib.getUTCDate())}`,
        jam: `${duaDigit(wib.getUTCHours())}:${duaDigit(wib.getUTCMinutes())}`,
    };
}

function tanggalWib(waktu: string): string {
    const wib = jamWib(waktu);
    const tanggal = `${duaDigit(wib.getUTCDate())}-${duaDigit(wib.getUTCMonth() + 1)}`;
    return `${tanggal}-${wib.getUTCFullYear()}`;
}

/** Angka yang diketik dirapikan menjadi DD-MM-YYYY: tanda hubung disisipkan otomatis. */
export function rapikanIsianTanggal(isian: string): string {
    const angka = isian.replace(/\D/g, '').slice(0, 8);
    const bagian = [angka.slice(0, 2), angka.slice(2, 4), angka.slice(4)];
    return bagian.filter((potongan) => potongan !== '').join('-');
}

/** Isian DD-MM-YYYY menjadi YYYY-MM-DD; tanggal yang tidak ada di kalender ditolak. */
export function bacaTanggal(isian: string): HasilBacaTanggal {
    const cocok = POLA_ISIAN.exec(isian.trim());
    if (cocok === null) return { sah: false };
    const [, hari, bulan, tahun] = cocok;
    const iso = `${tahun}-${bulan}-${hari}`;
    const tanggal = new Date(`${iso}T00:00:00Z`);
    const ada = !Number.isNaN(tanggal.getTime()) && tanggal.toISOString().startsWith(iso);
    return ada ? { sah: true, iso } : { sah: false };
}
