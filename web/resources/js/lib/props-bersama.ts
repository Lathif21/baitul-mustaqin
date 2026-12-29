// Props yang dibagikan server ke setiap halaman (HandleInertiaRequests::share).

export type PenggunaMasuk = {
    namaTampilan: string;
    isAdmin: boolean;
};

export type PropsBersama = {
    name: string;
    pengguna: PenggunaMasuk | null;
    // Aksi pos yang menunggu tinjauan dalam wilayah pengguna (OFF-02, D-83); null untuk tamu.
    perluDitinjau: number | null;
    status?: string | null;
    galat?: string | null;
};
