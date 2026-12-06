import { defineConfig } from 'vite-plus';
import { aturanLint, formatDasar } from '../../tooling/batas-kode';

export default defineConfig({
    lint: {
        ignorePatterns: ['node_modules/**'],
        rules: aturanLint,
        options: {
            denyWarnings: true,
            typeAware: true,
        },
    },
    fmt: {
        ...formatDasar,
    },
});
