import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';
import { aturanLint, formatDasar } from '../tooling/batas-kode';

export default defineConfig({
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.ts',
            refresh: ['resources/views/**'],
            // Server Laravel Rust melayani HTTP biasa di lokal.
            detectTls: false,
        }),
        inertia(),
        vue(),
        tailwindcss(),
    ]),
    server: {
        host: 'localhost',
        // Aplikasi menulis ke storage/ dan Cargo ke target/; keduanya bukan perubahan frontend.
        watch: { ignored: ['**/storage/**', '**/target/**', '**/src/**'] },
    },
    lint: {
        ignorePatterns: ['node_modules/**', 'public/**', 'storage/**', 'target/**'],
        rules: aturanLint,
        options: { denyWarnings: true, typeAware: true },
    },
    fmt: {
        ...formatDasar,
        ignorePatterns: ['**/*.md', 'resources/views/**', 'database/data/**'],
    },
});
