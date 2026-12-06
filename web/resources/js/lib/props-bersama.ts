// Props yang dibagikan server ke setiap halaman (HandleInertiaRequests::share).

export type PenggunaMasuk = {
    namaTampilan: string;
    isAdmin: boolean;
};

export type PropsBersama = {
    name: string;
    pengguna: PenggunaMasuk | null;
    status?: string | null;
    galat?: string | null;
};
