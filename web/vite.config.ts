import inertia from '@inertiajs/vite';
import { wayfinder } from '@laravel/vite-plugin-wayfinder';
import tailwindcss from '@tailwindcss/vite';
import vue from '@vitejs/plugin-vue';
import laravel from 'laravel-vite-plugin';
import { bunny } from 'laravel-vite-plugin/fonts';
import { defineConfig, lazyPlugins } from 'vite-plus';
import { aturanLint, formatDasar } from '../tooling/batas-kode';

const laravelOptions = {
    input: ['resources/css/app.css', 'resources/js/app.ts'],
    refresh: true,
    fonts: [bunny('Instrument Sans', { weights: [400, 500, 600] })],
};

const vueOptions = {
    template: {
        transformAssetUrls: { base: null, includeAbsolute: false },
    },
};

export default defineConfig({
    plugins: lazyPlugins(() => [
        laravel(laravelOptions),
        inertia(),
        tailwindcss(),
        vue(vueOptions),
        wayfinder({ formVariants: true }),
    ]),
    server: {
        watch: {
            ignored: [
                '**/.agents/**',
                '**/.claude/**',
                '**/.cursor/**',
                '**/.junie/**',
                '**/vendor/**',
            ],
        },
    },
    lint: {
        ignorePatterns: [
            'vendor/**',
            'node_modules/**',
            'public/**',
            'bootstrap/ssr/**',
            'tailwind.config.js',
            'resources/js/actions/**',
            'resources/js/components/ui/*',
            'resources/js/routes/**',
            'resources/js/wayfinder/**',
        ],
        rules: aturanLint,
        options: {
            denyWarnings: true,
            typeAware: true,
        },
    },
    fmt: {
        ...formatDasar,
        singleAttributePerLine: false,
        htmlWhitespaceSensitivity: 'css',
        ignorePatterns: [
            '.github/**',
            'composer.json',
            'resources/js/components/ui/*',
            'resources/views/mail/*',
        ],
        sortTailwindcss: {
            functions: ['clsx', 'cn', 'cva'],
            stylesheet: 'resources/css/app.css',
        },
    },
});
