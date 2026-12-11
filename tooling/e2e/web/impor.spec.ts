import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';

/** Lembar karangan: 2 baris terbaca dan 2 baris gagal (lihat fixtures/impor/README.md). */
const LEMBAR = readFileSync(
    new URL('../../../fixtures/impor/data-lama-sintetis.xlsx', import.meta.url),
);

/** Job antrean berjalan di worker terpisah; halaman memuat ulang tiap 2 detik. */
const BATAS_BACA_MS = 20_000;

test.describe('IMP-01 unggah file data lama', () => {
    test('Admin mengunggah file lalu melihat kemajuan dan baris gagal', async ({ page }) => {
        await masukSebagaiAdmin(page);
        await page.getByRole('link', { name: 'Impor data lama' }).click();

        await page.getByLabel(/File Excel/).setInputFiles({
            name: 'data-lama-sintetis.xlsx',
            mimeType: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
            buffer: LEMBAR,
        });
        await page.getByRole('button', { name: 'Unggah dan baca' }).click();

        await expect(page.getByRole('heading', { name: 'Kemajuan impor' })).toBeVisible();
        const status = page.getByRole('status');
        await expect(status).toHaveText('Selesai membaca 5 baris', { timeout: BATAS_BACA_MS });
        await expect(page.getByRole('row').filter({ hasText: 'Kolom nama kosong.' })).toHaveCount(
            1,
        );
        await expect(page.getByText('Ada lebih dari satu tanggal masuk.')).toBeVisible();
    });
});
