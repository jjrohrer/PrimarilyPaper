import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { StatusBanner } from './StatusBanner';
import type { SharedProps } from './types';
import { Wordmark } from './Wordmark';

/**
 * (ai) The frame for signed-out screens: one narrow card, centred. `sample` shows it inside another page (the
 * design language page): no second <main>, no tab title, and an h2 instead of the page's h1 (A11Y-53).
 */
export function AuthCard({
    title,
    children,
    footer,
    sample = false,
}: {
    title: string;
    children: ReactNode;
    footer?: ReactNode;
    sample?: boolean;
}) {
    const { status, warning } = usePage<SharedProps>().props;
    const Frame = sample ? 'div' : 'main';
    const Title = sample ? 'h2' : 'h1';

    return (
        <Frame className="flex min-h-screen items-center justify-center bg-paper px-4 text-ink">
            {!sample && <Head title={title} />}
            <div className="w-full max-w-sm">
                <div className="mb-6 text-center">
                    <Wordmark size="large" />
                    <p className="mt-1 text-sm text-ink-3">Contracts you can check yourself.</p>
                </div>
                <div className="rounded-lg border border-line bg-surface p-6">
                    <Title className="mb-4 text-lg font-semibold">{title}</Title>
                    <StatusBanner message={warning} tone="warning" />
                    <StatusBanner message={status} />
                    {children}
                </div>
                {footer && <div className="mt-4 text-center text-sm text-ink-2">{footer}</div>}
            </div>
        </Frame>
    );
}
