import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

declare const __BUILD__: string;
document.documentElement.dataset.build = __BUILD__;

void createInertiaApp({
    serverHead: true,
    // (ai) Every page names itself (A11Y-1): "Signatures · Globex – NDA – PrincipallyPaper".
    title: (title) => (title ? `${title} – PrincipallyPaper` : 'PrincipallyPaper'),
    progress: {
        // (ai) The page-load bar takes the accent token, so it follows the theme.
        color: 'var(--color-accent)',
    },
});

// (ai) After a form comes back with errors, put focus on the first invalid field so its error is read out (A11Y-13).
if (typeof document !== 'undefined') {
    router.on('error', () => {
        window.requestAnimationFrame(() =>
            window.requestAnimationFrame(() => document.querySelector<HTMLElement>('[aria-invalid="true"]')?.focus()),
        );
    });
}

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
