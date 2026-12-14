// TTP-04, D-85: kejadian penitipan, sesuai props dari server.
export const JENIS_KEJADIAN = ['hilang', 'rusak', 'tidak_sesuai'] as const;

export type JenisKejadian = (typeof JENIS_KEJADIAN)[number];

export const LABEL_JENIS_KEJADIAN: Record<JenisKejadian, string> = {
    hilang: 'Hilang',
    rusak: 'Rusak',
    tidak_sesuai: 'Tidak sesuai',
};

export type PenitipanKejadian = {
    id: string;
    santri: { id: string; nama: string; nomor: string | null };
    loker: string;
    dititipkanAt: string;
    diambilAt: string | null;
};

export type Kejadian = {
    jenis: JenisKejadian;
    keterangan: string;
    oleh: string | null;
    waktu: string;
};
