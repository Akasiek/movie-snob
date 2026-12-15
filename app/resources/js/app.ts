import 'vue-sonner/style.css';
import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/vue3';
import { toast } from 'vue-sonner';
import AppLayout from './layouts/AppLayout.vue';
import AuthLayout from './layouts/AuthLayout.vue';

void createInertiaApp({
    serverHead: true,
    layout: (name) => (name.startsWith('auth/') ? AuthLayout : AppLayout),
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

if (typeof document !== 'undefined') {
    router.on('flash', (event) => {
        const message = event.detail.flash.toast;

        if (message) {
            toast(message);
        }
    });
}
