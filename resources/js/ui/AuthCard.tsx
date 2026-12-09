import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { StatusBanner } from './StatusBanner';
import type { SharedProps } from './types';
import { Wordmark } from './Wordmark';

/** (ai) The frame for signed-out screens: one narrow card, centred. */
export function AuthCard({ title, children, footer }: { title: string; children: ReactNode; footer?: ReactNode }) {
    const { status, warning } = usePage<SharedProps>().props;

    return (
        <main className="flex min-h-screen items-center justify-center bg-paper px-4 text-ink">
            <Head title={title} />
            <div className="w-full max-w-sm">
                <div className="mb-6 text-center">
                    <Wordmark size="large" />
                    <p className="mt-1 text-sm text-ink-3">Contracts you can check yourself.</p>
                </div>
                <div className="rounded-lg border border-line bg-surface p-6">
                    <h1 className="mb-4 text-lg font-semibold">{title}</h1>
                    <StatusBanner message={warning} tone="warning" />
                    <StatusBanner message={status} />
                    {children}
                </div>
                {footer && <div className="mt-4 text-center text-sm text-ink-2">{footer}</div>}
            </div>
        </main>
    );
}
