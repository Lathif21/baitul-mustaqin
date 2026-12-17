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

/** Tanggal WIB beberapa hari lalu, sebagai isian DD-MM-YYYY. */
function tanggalWibLalu(hari: number): string {
    const wib = new Date(Date.now() + 7 * 60 * 60 * 1000 - hari * 24 * 60 * 60 * 1000);
    const duaDigit = (angka: number) => String(angka).padStart(2, '0');
    return `${duaDigit(wib.getUTCDate())}-${duaDigit(wib.getUTCMonth() + 1)}-${wib.getUTCFullYear()}`;
}

async function koreksiMasukKeKemarin(page: Page): Promise<void> {
    await page.getByRole('link', { name: 'Koreksi', exact: true }).click();
    await page.getByLabel('Tanggal waktu masuk').fill(tanggalWibLalu(1));
    await page.getByRole('button', { name: 'Simpan koreksi' }).click();
    await expect(page.getByText('Alasan koreksi wajib diisi.')).toBeVisible();
    await page.getByLabel('Alasan koreksi').fill('Pos mencatat masuk terlambat sehari.');
    await page.getByRole('button', { name: 'Simpan koreksi' }).click();
    await expect(page.getByRole('status')).toHaveText('Kedatangan dikoreksi.');
}

async function catatKejadianHilang(page: Page): Promise<void> {
    await page.getByRole('link', { name: 'Kejadian penitipan' }).click();
    await page.getByLabel('Hilang').check();
    await page.getByLabel('Keterangan').fill('Charger tidak ada di loker.');
    await page.getByRole('button', { name: 'Catat kejadian' }).click();
    await expect(page.getByRole('status')).toHaveText('Kejadian penitipan dicatat.');
}

/** Santri dari tes pertama, dipakai tes berikutnya dalam urutan yang sama. */
let santriMasuk = '';

test.describe.configure({ mode: 'serial' });

test.describe('SAN-05 kedatangan di profil santri', () => {
    test('scan masuk dari pos tampil dengan kamar, loker, dan barang titipan', async ({ page }) => {
        await masukSebagaiAdmin(page);
        const santriId = await santriDenganIzin(page);
        await tambahKamarPutra(page);
        const pos = { page, token: await tokenPerangkatBaru(page, `Pos Kedatangan ${AKHIRAN}`) };

        const status = await kirimAksi(pos, aksiMasuk(await idDariPos(pos, santriId)));

        expect(status).toEqual(['diterima', 'diterima']);
        santriMasuk = santriId;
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

test.describe('KED-04 dan TTP-04 koreksi dan kejadian di web', () => {
    test('KED-04 dan TTP-04 Admin mengoreksi waktu masuk dan mencatat kejadian', async ({
        page,
    }) => {
        await masukSebagaiAdmin(page);
        await page.goto(`/santri/${santriMasuk}`);

        await koreksiMasukKeKemarin(page);
        await expect(page.getByText('(1 hari')).toBeVisible();
        await page.getByRole('link', { name: 'Koreksi', exact: true }).click();
        const koreksi = page.getByRole('row').filter({ hasText: 'Waktu masuk' });
        await expect(koreksi).toContainText('Pos mencatat masuk terlambat sehari.');

        await page.goto(`/santri/${santriMasuk}`);
        await catatKejadianHilang(page);
        const kejadian = page.getByRole('row').filter({ hasText: 'Hilang' });
        await expect(kejadian).toContainText('Charger tidak ada di loker.');
    });
});

test.describe('KED-05 peringatan 6 minggu di beranda', () => {
    test('Admin melihat santri yang hari ini mencapai 6 minggu', async ({ page }) => {
        await masukSebagaiAdmin(page);
        await page.goto(`/santri/${santriMasuk}`);
        await page.getByRole('link', { name: 'Koreksi', exact: true }).click();
        await page.getByLabel('Tanggal waktu masuk').fill(tanggalWibLalu(42));
        await page.getByLabel('Alasan koreksi').fill('Uji peringatan 6 minggu.');
        await page.getByRole('button', { name: 'Simpan koreksi' }).click();
        await expect(page.getByRole('status')).toHaveText('Kedatangan dikoreksi.');

        await page.getByRole('link', { name: 'Beranda' }).click();
        const peringatan = page.getByRole('region', { name: /mencapai 6 minggu di pondok/ });
        const baris = peringatan.getByRole('listitem').filter({ hasText: KAMAR });
        await expect(baris).toContainText('Hari ini 6 minggu');
        await baris.getByRole('link').click();
        await expect(page).toHaveURL(`/santri/${santriMasuk}`);
        await expect(page.getByRole('heading', { name: 'Sedang di pondok' })).toBeVisible();
    });
});
