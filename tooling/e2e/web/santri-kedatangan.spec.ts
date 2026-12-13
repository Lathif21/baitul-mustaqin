import { randomUUID } from 'node:crypto';
import { expect, test, type Page } from '@playwright/test';
import { masukSebagaiAdmin } from './bantuan';
import {
    cariDiTarik,
    izinAktif,
    kirimAksi,
    tokenPerangkatBaru,
    type Aksi,
    type Pos,
} from './pos-uji';
import { bukaProfil, daftarkanSantri, nikUji } from './santri-uji';

/** Akhiran unik per jalan untuk nomor kamar, nama jenis barang, dan kode tanda terima. */
const AKHIRAN = Date.now().toString(36);
const KAMAR = `K-${AKHIRAN}`;
const BARANG = `Ponsel ${AKHIRAN}`;

type IdMasuk = { santriId: string; izinId: string; kamarId: string; lokerId: string };

async function santriDenganIzin(page: Page): Promise<string> {
    await bukaProfil(page, await daftarkanSantri(page, nikUji(901)));
    await page.waitForURL(/\/santri\/[0-9a-f-]{36}$/);
    const santriId = new URL(page.url()).pathname.split('/')[2] ?? '';
    await page.getByRole('link', { name: 'Terbitkan izin' }).click();
    await page.getByRole('button', { name: 'Terbitkan izin' }).click();
    await expect(page.getByRole('status')).toHaveText('Izin terbit dan berlaku 30 hari.');
    return santriId;
}

async function tambahKamarPutra(page: Page): Promise<void> {
    await page.goto('/kamar/baru');
    await page.getByLabel('Nomor kamar').fill(KAMAR);
    await page.getByLabel('Putra').check();
    await page.getByRole('button', { name: 'Simpan' }).click();
    await expect(page.getByRole('status')).toHaveText('Kamar ditambahkan.');
}

/** Kamar baru ditahan tarik data beberapa detik (D-78), jadi ditunggu sampai muncul. */
async function idKamar(pos: Pos): Promise<string> {
    let id = '';
    const cari = async () => {
        const kamar = await cariDiTarik(pos, 'kamar', (baris) => baris.nomor === KAMAR);
        id = typeof kamar?.id === 'string' ? kamar.id : '';
        return id;
    };
    await expect.poll(cari, { timeout: 20_000 }).not.toBe('');
    return id;
}

async function idDariPos(pos: Pos, santriId: string): Promise<IdMasuk> {
    const kamarId = await idKamar(pos);
    const loker = await cariDiTarik(pos, 'loker', (baris) => baris.kode === 'PA-001');
    const lokerId = typeof loker?.id === 'string' ? loker.id : '';
    return { santriId, izinId: await izinAktif(pos, santriId), kamarId, lokerId };
}

/** Penitipan di loker PA-001 dengan satu barang berjenis itu. */
function penitipan(id: IdMasuk, jenisBarangId: string) {
    const barang = {
        id: randomUUID(),
        jenis_barang_id: jenisBarangId,
        jumlah: 1,
        keterangan: null,
    };
    return {
        id: randomUUID(),
        loker_id: id.lokerId,
        kode_tanda_terima: `TT-${AKHIRAN}`,
        barang: [barang],
    };
}

/** Jenis barang baru dari pos, lalu scan masuk yang menitipkan satu barang jenis itu. */
function aksiMasuk(id: IdMasuk): Aksi[] {
    const jenisBarangId = randomUUID();
    const masuk = {
        kedatangan_id: randomUUID(),
        santri_id: id.santriId,
        izin_id: id.izinId,
        kamar_id: id.kamarId,
        penitipan: penitipan(id, jenisBarangId),
    };
    const jenisBaru = { jenis_barang_id: jenisBarangId, nama: BARANG };
    return [
        { id: randomUUID(), jenis: 'jenis_barang_baru', isi: jenisBaru },
        { id: randomUUID(), jenis: 'scan_masuk', isi: masuk },
    ];
}

test.describe('SAN-05 kedatangan di profil santri', () => {
    test('scan masuk dari pos tampil dengan kamar, loker, dan barang titipan', async ({ page }) => {
        await masukSebagaiAdmin(page);
        const santriId = await santriDenganIzin(page);
        await tambahKamarPutra(page);
        const pos = { page, token: await tokenPerangkatBaru(page, `Pos Kedatangan ${AKHIRAN}`) };

        const status = await kirimAksi(pos, aksiMasuk(await idDariPos(pos, santriId)));

        expect(status).toEqual(['diterima', 'diterima']);
        await page.goto(`/santri/${santriId}`);
        await expect(page.getByRole('heading', { name: 'Sedang di pondok' })).toBeVisible();
        await expect(page.getByText(/Loker PA-001/)).toBeVisible();
        const barang = page.getByRole('list', { name: 'Barang titipan' });
        await expect(barang).toContainText(`${BARANG} × 1`);
        const baris = page.getByRole('row').filter({ hasText: 'Masih di pondok' });
        await expect(baris).toContainText('Ke-1');
        await expect(baris).toContainText(KAMAR);
    });
});
