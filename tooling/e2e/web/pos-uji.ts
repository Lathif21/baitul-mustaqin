// Peran aplikasi pos di e2e web: memakai token perangkat untuk menarik data dan mengirim aksi
// lewat `/api/pos/` (D-76, D-78), selagi aplikasi pos sendiri belum dibangun (Langkah 6).
import { expect, type Page } from '@playwright/test';
import { USERNAME_ADMIN_E2E } from './siapkan-admin';

export type Aksi = { id: string; jenis: string; isi: object };
type Baris = Record<string, string | number | boolean | null>;

/** Halaman tes dengan token perangkat yang sedang dipakai sebagai aplikasi pos. */
export type Pos = { page: Page; token: string };

function header(pos: Pos) {
    return { Authorization: `Bearer ${pos.token}` };
}

/** Admin mendaftarkan perangkat; token sinkron hanya tampil sekali setelah pendaftaran. */
export async function tokenPerangkatBaru(page: Page, nama: string): Promise<string> {
    await page.goto('/perangkat/baru');
    await page.getByLabel(/Nama perangkat/).fill(nama);
    await page.getByRole('button', { name: 'Daftarkan' }).click();
    await expect(page.getByRole('heading', { name: nama })).toBeVisible();
    return page.getByLabel('Token sinkron').inputValue();
}

/** ID akun Admin e2e, dibaca dari tautan reset password di daftar akun. */
export async function idAdmin(page: Page): Promise<string> {
    await page.goto('/akun');
    const baris = page.getByRole('row').filter({ hasText: USERNAME_ADMIN_E2E });
    const alamat = await baris.getByRole('link', { name: 'Reset password' }).getAttribute('href');
    return alamat?.split('/')[2] ?? '';
}

/** Baris pertama tabel tarik yang cocok; baris yang baru berubah ditahan server beberapa detik. */
export async function cariDiTarik(
    pos: Pos,
    tabel: string,
    cocok: (baris: Baris) => boolean,
): Promise<Baris | undefined> {
    let cursor: string | null = null;
    do {
        const kueri = cursor ? `?cursor=${encodeURIComponent(cursor)}` : '';
        const jawaban = await pos.page.request.get(`/api/pos/tarik/${tabel}${kueri}`, {
            headers: header(pos),
        });
        const isi = (await jawaban.json()) as { data: Baris[]; cursor: string | null };
        const ketemu = isi.data.find(cocok);
        if (ketemu) return ketemu;
        cursor = isi.cursor;
    } while (cursor);
    return undefined;
}

export async function izinAktif(pos: Pos, santriId: string): Promise<string> {
    const jawaban = await pos.page.request.get(`/api/pos/santri/${santriId}`, {
        headers: header(pos),
    });
    const isi = (await jawaban.json()) as { izin: { id: string }[] };
    return isi.izin[0]?.id ?? '';
}

/** Mengirim aksi atas nama Admin pada waktu sekarang; mengembalikan status tiap aksi. */
export async function kirimAksi(pos: Pos, aksi: Aksi[]): Promise<string[]> {
    const penggunaId = await idAdmin(pos.page);
    const terjadiAt = new Date().toISOString();
    const lengkap = aksi.map((satu) => ({
        ...satu,
        pengguna_id: penggunaId,
        terjadi_at: terjadiAt,
    }));
    const jawaban = await pos.page.request.post('/api/pos/aksi', {
        headers: header(pos),
        data: { aksi: lengkap },
    });
    const isi = (await jawaban.json()) as { hasil: { status: string }[] };
    return isi.hasil.map((satu) => satu.status);
}
