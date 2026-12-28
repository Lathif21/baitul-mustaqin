import { expect, test, type Page } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';
import {
    DONOMULYO,
    bukaProfil,
    daftarkanSantri,
    isiDataSantri,
    nikUji,
    pilihFotoFile,
    pngPolos,
} from './santri-uji';

/** Baris santri bernomor itu di daftar santri yang kedatangan sebelumnya belum diisi. */
async function barisBelumDiisi(page: Page, nomor: string) {
    await page.getByRole('link', { name: 'Daftar santri', exact: true }).click();
    await page.getByRole('link', { name: 'Kedatangan belum diisi' }).click();
    await expect(page.getByRole('link', { name: 'Kedatangan belum diisi' })).toHaveAttribute(
        'aria-current',
        'true',
    );
    return page.getByRole('row').filter({ hasText: nomor });
}

async function isiKedatanganSebelumnya(page: Page, jumlah: string): Promise<void> {
    await page.getByRole('link', { name: 'Isi kedatangan sebelumnya' }).click();
    await page.getByLabel('Jumlah kedatangan sebelumnya').fill(jumlah);
    await page.getByRole('button', { name: 'Simpan' }).click();
    await expect(page.getByRole('status')).toHaveText('Jumlah kedatangan sebelumnya tersimpan.');
}

test.describe('SAN-05 dan SAN-06 profil santri', () => {
    test('Admin mengisi kedatangan sebelumnya dan status dihitung ulang', async ({ page }) => {
        await masukSebagaiAdmin(page);
        const nomor = await daftarkanSantri(page, nikUji(501));
        await expect(await barisBelumDiisi(page, nomor)).toHaveCount(1);

        await bukaProfil(page, nomor);
        await expect(page.getByText('Belum pernah datang')).toBeVisible();
        await isiKedatanganSebelumnya(page, '9');

        await expect(page.getByText('Ke-9')).toBeVisible();
        await expect(page.getByText('9 kali')).toBeVisible();
        await expect(await barisBelumDiisi(page, nomor)).toHaveCount(0);
    });
});

test.describe('NIK-02 NIK unik', () => {
    test('NIK yang sudah dipakai menaut ke profil pemiliknya', async ({ page }) => {
        await masukSebagaiAdmin(page);
        const nomor = await daftarkanSantri(page, nikUji(502));
        await isiDataSantri(page, nikUji(502), DONOMULYO);
        await pilihFotoFile(page, pngPolos(600, 800));
        await page.getByRole('button', { name: 'Simpan' }).click();

        await page.getByRole('link', { name: 'Buka profil santri pemilik NIK ini' }).click();
        await expect(page.getByRole('heading', { name: 'Santri Sintetis E2E' })).toBeVisible();
        await expect(page.getByText(nomor)).toBeVisible();
    });
});

test.describe('D-100 ubah data santri', () => {
    test('Admin mengoreksi nama dan profil memakai nama baru', async ({ page }) => {
        await masukSebagaiAdmin(page);
        const nomor = await daftarkanSantri(page, nikUji(503));
        await bukaProfil(page, nomor);

        await page.getByRole('link', { name: 'Ubah data' }).click();
        await page.getByLabel('Nama').fill('Santri Sintetis Koreksi');
        await page.getByRole('button', { name: 'Simpan' }).click();

        await expect(page.getByRole('status')).toHaveText('Data santri tersimpan.');
        await expect(page.getByText('Santri Sintetis Koreksi').first()).toBeVisible();
    });
});
