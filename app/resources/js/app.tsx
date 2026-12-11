import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

const storedTheme = typeof localStorage === 'undefined' ? null : localStorage.getItem('engram-theme');
if (storedTheme) document.documentElement.dataset.theme = storedTheme;

void createInertiaApp({
    serverHead: true,
    progress: {
        color:
            storedTheme === 'dark' ||
            ((storedTheme === null || storedTheme === 'auto') &&
                typeof window !== 'undefined' &&
                window.matchMedia('(prefers-color-scheme: dark)').matches)
                ? '#FFFFFF'
                : '#304B8E',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
