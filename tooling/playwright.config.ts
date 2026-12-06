import { defineConfig, devices } from '@playwright/test';

const PORT = 8010;
const alamatWeb = `http://127.0.0.1:${PORT}`;

export default defineConfig({
    testDir: './e2e/web',
    fullyParallel: true,
    forbidOnly: true,
    retries: 0,
    reporter: process.env.CI ? 'github' : 'list',
    use: {
        baseURL: alamatWeb,
        locale: 'id-ID',
        timezoneId: 'Asia/Jakarta',
        trace: 'retain-on-failure',
    },
    projects: [{ name: 'chromium', use: { ...devices['Desktop Chrome'] } }],
    webServer: {
        command: `node scripts/server-e2e.mjs ${PORT}`,
        url: `${alamatWeb}/login`,
        reuseExistingServer: !process.env.CI,
        timeout: 120_000,
    },
});
