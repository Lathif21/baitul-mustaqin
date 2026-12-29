// Proksi TCP di antara aplikasi pos dan server e2e, agar tes bisa memutus jaringan pos (OFF-01)
// tanpa menghentikan server yang juga dipakai web. Putus menolak sambungan baru dan memutus yang
// masih terbuka (klien HTTP pos memakai ulang sambungan).
import { createServer, connect, type Server, type Socket } from 'node:net';

export class Proksi {
    private readonly terbuka = new Set<Socket>();
    private server: Server | undefined;

    constructor(
        private readonly portProksi: number,
        private readonly portServer: number,
    ) {}

    sambung(): Promise<void> {
        return new Promise((selesai) => {
            this.server = createServer((klien) => this.teruskan(klien));
            this.server.listen(this.portProksi, '127.0.0.1', selesai);
        });
    }

    putus(): Promise<void> {
        return new Promise((selesai) => {
            for (const soket of this.terbuka) soket.destroy();
            if (this.server === undefined) return selesai();
            this.server.close(() => selesai());
        });
    }

    private teruskan(klien: Socket): void {
        const hulu = connect(this.portServer, '127.0.0.1');
        for (const soket of [klien, hulu]) {
            this.terbuka.add(soket);
            soket.on('close', () => this.terbuka.delete(soket));
            soket.on('error', () => soket.destroy());
        }
        klien.pipe(hulu).pipe(klien);
    }
}
