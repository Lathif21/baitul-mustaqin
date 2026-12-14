import { randomUUID } from 'node:crypto';
import { expect, test, type Page } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';
import { kirimAksi, tokenPerangkatBaru } from './pos-uji';
import { bukaProfil, daftarkanSantri, nikUji } from './santri-uji';

// OFF-02, D-83: aksi pos yang ditolak tampil di web, dan Admin menandainya sudah ditinjau.

/** Santri baru tanpa izin; mengembalikan nomor santri dan ID-nya. */
async function santriTanpaIzin(page: Page): Promise<{ nomor: string; id: string }> {
    const nomor = await daftarkanSantri(page, nikUji(902));
    await bukaProfil(page, nomor);
    await page.waitForURL(/\/santri\/[0-9a-f-]{36}$/);
    return { nomor, id: new URL(page.url()).pathname.split('/')[2] ?? '' };
}

/** Pos mengirim scan masuk santri itu; server menolaknya karena santri tidak punya izin aktif. */
async function scanMasukDitolak(page: Page, santriId: string): Promise<string[]> {
    const pos = { page, token: await tokenPerangkatBaru(page, `Pos tinjau ${Date.now()}`) };
    const isi = {
        kedatangan_id: randomUUID(),
        santri_id: santriId,
        izin_id: randomUUID(),
        kamar_id: randomUUID(),
        penitipan: null,
    };
    return kirimAksi(pos, [{ id: randomUUID(), jenis: 'scan_masuk', isi }]);
}

async function tinjauDenganCatatan(page: Page, catatan: string): Promise<void> {
    await page.getByRole('button', { name: 'Tandai sudah ditinjau' }).click();
    await expect(page.getByText('Catatan tinjauan wajib diisi.')).toBeVisible();
    await page.getByLabel('Catatan tinjauan').fill(catatan);
    await page.getByRole('button', { name: 'Tandai sudah ditinjau' }).click();
    await expect(page.getByRole('status')).toHaveText('Aksi ditandai sudah ditinjau.');
}

test('OFF-02 Admin meninjau scan masuk yang ditolak karena tanpa izin', async ({ page }) => {
    await masukSebagaiAdmin(page);
    const santri = await santriTanpaIzin(page);
    expect(await scanMasukDitolak(page, santri.id)).toEqual(['ditolak']);

    await page.goto('/');
    await expect(page.getByText(/aksi dari pos ditolak dan perlu ditinjau/)).toBeVisible();
    await page
        .getByRole('link', { name: /Aksi pos ditolak/ })
        .first()
        .click();
    const baris = page.getByRole('row').filter({ hasText: santri.nomor });
    await expect(baris).toContainText('Santri tidak punya izin aktif.');
    await baris.getByRole('link', { name: 'Tinjau' }).click();
    await tinjauDenganCatatan(page, 'Santri datang sebelum izin terbit.');

    await expect(baris).toHaveCount(0);
    await page.getByRole('link', { name: 'Sudah ditinjau' }).click();
    await expect(baris).toContainText('Santri datang sebelum izin terbit.');
});
