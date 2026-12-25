import '../css/app.css';
import { createInertiaApp, router, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { ImpersonationBanner } from './ui';
import type { SharedProps } from './ui';

declare const __BUILD__: string;
document.documentElement.dataset.build = __BUILD__;

const productName = readProductName();

function readProductName(): string {
    if (typeof document === 'undefined') return '';
    try {
        const page = JSON.parse(document.querySelector('script[data-page]')?.textContent ?? '{}');
        return typeof page.props?.name === 'string' ? page.props.name : '';
    } catch {
        return '';
    }
}

/** (ai) Around every page, whatever frame it uses, so an admin can always see they're in someone else's account. */
function Everywhere({ children }: { children: ReactNode }) {
    const { viewer, impersonating } = usePage<SharedProps>().props;

    return (
        <>
            {impersonating && viewer && <ImpersonationBanner name={viewer.name} email={viewer.email} />}
            {children}
        </>
    );
}

void createInertiaApp({
    layout: () => Everywhere,
    serverHead: true,
    // (ai) Every page names itself (A11Y-1): "Signatures · Globex – NDA – <product name>". The name is APP_NAME, read
    // once from the first page's shared props, so renaming the product never needs a code change.
    title: (title) => (title && productName ? `${title} – ${productName}` : title || productName),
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
