import { expect, test } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';
import {
    DONOMULYO,
    isiDataSantri,
    nikUji,
    simpanDanLihatNomor,
    tungguPratinjauFoto,
} from './santri-uji';

// Kamera palsu Chromium: video uji bawaan, izin kamera diberikan tanpa dialog.
test.use({
    permissions: ['camera'],
    launchOptions: {
        args: ['--use-fake-device-for-media-stream', '--use-fake-ui-for-media-stream'],
    },
});

test.describe('FOTO-01 foto dari kamera', () => {
    test('Admin mengambil foto santri dari kamera lalu meng-crop-nya', async ({ page }) => {
        await masukSebagaiAdmin(page);
        await page.goto('/santri/baru');
        await isiDataSantri(page, nikUji(201), DONOMULYO);

        await page.getByRole('button', { name: 'Ambil dari kamera' }).click();
        await expect(page.getByLabel('Pratinjau kamera')).toBeVisible();
        await page.getByRole('button', { name: 'Jepret' }).click();
        await page.getByRole('button', { name: 'Pakai foto' }).click();
        await tungguPratinjauFoto(page);

        await simpanDanLihatNomor(page);
    });
});
