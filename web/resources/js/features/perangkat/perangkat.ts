// Perangkat pos dari server (AUTH-05, D-76). Token tidak pernah ada di sini; hanya statusnya.
export interface Perangkat {
    id: string;
    nama: string;
    terakhirSinkronAt: string | null;
    isTokenDicabut: boolean;
}
