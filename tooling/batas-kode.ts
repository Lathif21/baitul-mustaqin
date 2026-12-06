// Batas kode dari CLAUDE.md untuk TypeScript dan Vue (D-44).
// Dipakai vite.config.ts di web dan packages/ui agar kedua workspace memakai batas yang sama.
import type { defineConfig } from 'vite-plus';

type ViteConfig = Extract<Parameters<typeof defineConfig>[0], { lint?: unknown }>;
type LintRules = NonNullable<NonNullable<ViteConfig['lint']>['rules']>;

export const aturanLint: LintRules = {
    'max-lines-per-function': ['error', { max: 20, skipBlankLines: true, skipComments: true }],
    'max-params': ['error', { max: 3 }],
    'max-lines': ['error', { max: 500, skipBlankLines: true, skipComments: true }],
    'typescript/switch-exhaustiveness-check': 'error',
    'typescript/ban-ts-comment': 'error',
    'typescript/no-explicit-any': 'error',
};

export const formatDasar = {
    printWidth: 100,
    tabWidth: 4,
    singleQuote: true,
    semi: true,
};
