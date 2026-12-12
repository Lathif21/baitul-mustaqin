import '../css/app.css';
import { createInertiaApp } from '@inertiajs/vue3';

const namaAplikasi = 'Baitul Mustaqin';

void createInertiaApp({
    title: (judul) => (judul ? `${judul} - ${namaAplikasi}` : namaAplikasi),
    progress: { color: '#166534' },
});
