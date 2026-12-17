import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { DialogProvider } from './components/Dialogs';

void createInertiaApp({
    withApp: (app) => <DialogProvider>{app}</DialogProvider>,
    serverHead: true,
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
