import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { StatusBanner } from './StatusBanner';
import type { SharedProps } from './types';

/** (ai) The frame for signed-out screens: one narrow card, centred. */
export function AuthCard({ title, children, footer }: { title: string; children: ReactNode; footer?: ReactNode }) {
    const { status, name } = usePage<SharedProps>().props;

    return (
        <div className="flex min-h-screen items-center justify-center bg-stone-50 px-4 text-stone-900">
            <div className="w-full max-w-sm">
                <p className="mb-2 text-center text-sm text-stone-500">{name}</p>
                <div className="rounded-lg border border-stone-300 bg-white p-6">
                    <h1 className="mb-4 text-xl font-semibold">{title}</h1>
                    <StatusBanner message={status} />
                    {children}
                </div>
                {footer && <div className="mt-4 text-center text-sm text-stone-600">{footer}</div>}
            </div>
        </div>
    );
}
