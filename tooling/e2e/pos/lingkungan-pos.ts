// Nilai yang disiapkan `wdio.pos.conf.ts` sebelum tes berjalan (server, token, data sintetis).

export function lingkungan(nama: string): string {
    const nilai = process.env[nama];
    if (nilai === undefined || nilai === '') {
        throw new Error(`${nama} belum disiapkan oleh wdio.pos.conf.ts.`);
    }
    return nilai;
}
