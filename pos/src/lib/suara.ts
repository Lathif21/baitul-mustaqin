// Bunyi hasil scan (UI-03): satu nada tinggi untuk berhasil, dua nada rendah untuk penolakan,
// sehingga petugas tahu hasilnya tanpa melihat layar. Dibuat dengan Web Audio, tanpa berkas suara.
import type { NadaNotifikasi } from '@baitul-mustaqin/ui';

type Nada = { frekuensi: number; mulai: number; lama: number };

const POLA: Record<NadaNotifikasi, Nada[]> = {
    berhasil: [{ frekuensi: 1320, mulai: 0, lama: 0.12 }],
    ditolak: [
        { frekuensi: 330, mulai: 0, lama: 0.18 },
        { frekuensi: 330, mulai: 0.25, lama: 0.18 },
    ],
    info: [{ frekuensi: 880, mulai: 0, lama: 0.1 }],
};

let konteks: AudioContext | null = null;

export function bunyikan(nada: NadaNotifikasi): void {
    konteks ??= new AudioContext();
    for (const bagian of POLA[nada]) mainkan(konteks, bagian);
}

function mainkan(audio: AudioContext, { frekuensi, mulai, lama }: Nada): void {
    const osilator = audio.createOscillator();
    const penguat = audio.createGain();
    osilator.frequency.value = frekuensi;
    penguat.gain.value = 0.2;
    osilator.connect(penguat).connect(audio.destination);
    osilator.start(audio.currentTime + mulai);
    osilator.stop(audio.currentTime + mulai + lama);
}
