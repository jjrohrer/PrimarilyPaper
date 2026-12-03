import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { StatusBanner } from './StatusBanner';
import type { SharedProps } from './types';
import { Wordmark } from './Wordmark';

/** (ai) The frame for signed-out screens: one narrow card, centred. */
export function AuthCard({ title, children, footer }: { title: string; children: ReactNode; footer?: ReactNode }) {
    const { status, warning } = usePage<SharedProps>().props;

    return (
        <div className="flex min-h-screen items-center justify-center bg-stone-50 px-4 text-stone-900">
            <div className="w-full max-w-sm">
                <div className="mb-6 text-center">
                    <Wordmark size="large" />
                    <p className="mt-1 text-sm text-stone-500">Contracts you can check yourself.</p>
                </div>
                <div className="rounded-lg border border-stone-300 bg-white p-6">
                    <h1 className="mb-4 text-xl font-semibold">{title}</h1>
                    <StatusBanner message={warning} tone="warning" />
                    <StatusBanner message={status} />
                    {children}
                </div>
                {footer && <div className="mt-4 text-center text-sm text-stone-600">{footer}</div>}
            </div>
        </div>
    );
}
