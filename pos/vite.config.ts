import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import { defineConfig, lazyPlugins } from 'vite-plus';
import { aturanLint, formatDasar } from '../tooling/batas-kode';

// Port tetap karena `devUrl` di src-tauri/tauri.conf.json menunjuk ke sini.
const PORT_DEV = 5180;

export default defineConfig({
    plugins: lazyPlugins(() => [vue(), tailwindcss()]),
    clearScreen: false,
    server: {
        host: 'localhost',
        port: PORT_DEV,
        strictPort: true,
        watch: { ignored: ['**/src-tauri/**'] },
    },
    lint: {
        ignorePatterns: ['dist/**', 'src-tauri/**'],
        rules: aturanLint,
        options: { denyWarnings: true, typeAware: true },
    },
    fmt: {
        ...formatDasar,
        ignorePatterns: ['**/*.md', 'src-tauri/gen/**'],
    },
});
