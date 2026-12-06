// Waktu disimpan dan dikirim dalam UTC; layar selalu menampilkan WIB (DD-MM-YYYY HH:mm).

const formatWib = new Intl.DateTimeFormat('id-ID', {
    timeZone: 'Asia/Jakarta',
    day: '2-digit',
    month: '2-digit',
    year: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    hourCycle: 'h23',
});

export function formatWaktuWib(iso: string): string {
    const bagian = Object.fromEntries(
        formatWib.formatToParts(new Date(iso)).map((satu) => [satu.type, satu.value]),
    );
    return `${bagian.day}-${bagian.month}-${bagian.year} ${bagian.hour}:${bagian.minute} WIB`;
}
