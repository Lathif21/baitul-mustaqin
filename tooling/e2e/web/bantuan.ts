import type { Page } from '@playwright/test';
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
