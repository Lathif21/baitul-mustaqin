import { expect, type Page } from '@playwright/test';
import { USERNAME_ADMIN_E2E } from './siapkan-admin';

export function passwordAdmin(): string {
    const password = process.env.E2E_PASSWORD_ADMIN;
    if (password === undefined) {
        throw new Error('E2E_PASSWORD_ADMIN belum disiapkan oleh globalSetup.');
    }
    return password;
}

export async function masuk(page: Page, username: string, password: string): Promise<void> {
    await page.goto('/masuk');
    await page.getByLabel('Username').fill(username);
    await page.getByLabel('Password').fill(password);
    await page.getByRole('button', { name: 'Masuk' }).click();
}

export async function masukSebagaiAdmin(page: Page): Promise<void> {
    await masuk(page, USERNAME_ADMIN_E2E, passwordAdmin());
    await page.waitForURL((alamat) => alamat.pathname === '/');
}

/** Menunggu logout selesai; tanpa ini `/masuk` bisa terbuka saat sesi lama masih aktif. */
export async function keluar(page: Page): Promise<void> {
    await page.getByRole('button', { name: 'Keluar' }).click();
    await page.waitForURL((alamat) => alamat.pathname === '/masuk');
}

export const PASSWORD_DPD = 'password-dpd-sintetis';

/** Dijalankan dari halaman Kelola akun oleh Admin yang sudah masuk. */
export async function buatAkunDpd(page: Page, username: string): Promise<void> {
    await page.getByRole('link', { name: 'Tambah akun' }).click();
    await page.getByLabel('Username').fill(username);
    await page.getByLabel('Nama tampilan').fill('DPD Uji E2E');
    await pilihDariDaftar(page, 'Kab/kota DPD', 'Kabupaten Malang');
    await page.getByLabel('Password (minimal 10 karakter)').fill(PASSWORD_DPD);
    await page.getByLabel('Ulangi password').fill(PASSWORD_DPD);
    await page.getByRole('button', { name: 'Simpan' }).click();
    await expect(page.getByRole('status')).toHaveText('Akun dibuat.');
}

/** Membuka dropdown berkotak cari (IsianPilihan), mencari `nama`, lalu memilihnya (WIL-02). */
export async function pilihDariDaftar(page: Page, label: string, nama: string): Promise<void> {
    await page.getByLabel(label, { exact: true }).click();
    await page.getByRole('combobox', { name: `Cari ${label.toLowerCase()}` }).fill(nama);
    await page.getByRole('option', { name: nama, exact: true }).click();
}

/** Memilih pilihan pertama dari dropdown berkotak cari. */
export async function pilihPertamaDariDaftar(page: Page, label: string): Promise<void> {
    await page.getByLabel(label, { exact: true }).click();
    await page.getByRole('option').first().click();
}
