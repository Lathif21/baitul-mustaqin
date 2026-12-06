// Lint dan format untuk workspace tooling (skrip root, tes end-to-end, batas kode bersama).
import { defineConfig } from 'vite-plus';
import { aturanLint, formatDasar } from './batas-kode';

export default defineConfig({
    lint: {
        ignorePatterns: ['node_modules/**', 'test-results/**', 'playwright-report/**'],
        rules: aturanLint,
        options: {
            denyWarnings: true,
            typeAware: true,
        },
    },
    fmt: {
        ...formatDasar,
        ignorePatterns: ['test-results/**', 'playwright-report/**'],
    },
});
