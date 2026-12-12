import { expect, test, type Page } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';

/** Nama khusus tes ini, agar barisnya tidak tertukar dengan perangkat dari tes lain. */
const NAMA_PERANGKAT = 'Pos Uji E2E';

async function statusApi(page: Page, token: string): Promise<number> {
    const jawaban = await page.request.get('/api/pos/perangkat', {
        headers: { Authorization: `Bearer ${token}` },
    });
    return jawaban.status();
}

test.describe('AUTH-05 perangkat pos', () => {
    test('Admin mendaftarkan perangkat, memakai tokennya, lalu mencabutnya', async ({ page }) => {
        await masukSebagaiAdmin(page);
        await page.getByRole('link', { name: 'Perangkat pos' }).click();
        await page.getByRole('link', { name: 'Daftarkan perangkat' }).click();
        await page.getByLabel(/Nama perangkat/).fill(NAMA_PERANGKAT);
        await page.getByRole('button', { name: 'Daftarkan' }).click();

        await expect(page.getByRole('heading', { name: NAMA_PERANGKAT })).toBeVisible();
        const token = await page.getByLabel('Token sinkron').inputValue();
        expect(token).toHaveLength(40);
        expect(await statusApi(page, token)).toBe(200);

        page.once('dialog', (dialog) => dialog.accept());
        await page.getByRole('button', { name: 'Cabut token' }).click();
        await expect(page.getByRole('status')).toHaveText('Token perangkat dicabut.');
        await expect(page.getByLabel('Token sinkron')).toHaveCount(0);
        expect(await statusApi(page, token)).toBe(401);
    });
});
