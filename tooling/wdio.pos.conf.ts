// WebdriverIO untuk e2e aplikasi pos lewat tauri-driver, hanya di Windows lokal,
// karena token perangkat disimpan di Windows Credential Manager. Jalankan `npm run test:e2e:pos`.
import siapkanAdmin from './e2e/web/siapkan-admin';
import { siapkanDataWeb } from './e2e/pos/data-web';
import {
    APLIKASI_POS,
    PORT_DRIVER,
    buildPos,
    hentikanSemua,
    jalankanServerWeb,
    jalankanTauriDriver,
    siapkanLingkunganPos,
} from './scripts/pos-e2e.mjs';

/** Pos dibuild, server web dan data sintetis siap, lalu tauri-driver menunggu sesi tes. */
async function siapkan(): Promise<void> {
    buildPos();
    const alamatWeb = await jalankanServerWeb();
    siapkanAdmin();
    const data = await siapkanDataWeb(alamatWeb);
    process.env.E2E_POS_ALAMAT_SERVER = alamatWeb;
    process.env.E2E_POS_TOKEN = data.token;
    for (const [santri, nomor] of Object.entries(data.nomor)) {
        process.env[`E2E_POS_NOMOR_${santri.toUpperCase()}`] = nomor;
    }
    process.env.E2E_POS_KAMAR = data.kamar;
    siapkanLingkunganPos();
    await jalankanTauriDriver();
}

export const config: WebdriverIO.Config = {
    runner: 'local',
    specs: ['./e2e/pos/**/*.e2e.ts'],
    maxInstances: 1,
    hostname: '127.0.0.1',
    port: PORT_DRIVER,
    capabilities: [{ 'tauri:options': { application: APLIKASI_POS } } as WebdriverIO.Capabilities],
    logLevel: 'warn',
    framework: 'mocha',
    mochaOpts: { ui: 'bdd', timeout: 180_000 },
    onPrepare: async () => {
        // Persiapan yang gagal menghentikan tes; WebdriverIO sendiri hanya mencatatnya lalu lanjut.
        await siapkan().catch((galat: unknown) => {
            console.error(galat);
            hentikanSemua();
            process.exit(1);
        });
    },
    onComplete: () => hentikanSemua(),
};
