import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/vue3';
import AppLayout from './layouts/AppLayout.vue';

void createInertiaApp({
    serverHead: true,
    layout: () => AppLayout,
    progress: {
        color: '#fafafa',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
