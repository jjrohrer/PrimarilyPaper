import type { ReactNode } from 'react';

import { SiteFooter, Wordmark } from '../ui';
import { LEGAL } from './details';

/** (ai) The frame for Terms, Privacy and Contact: wordmark, title, the draft notice while there is one, and the footer. */
export function LegalPage({ title, children }: { title: string; children: ReactNode }) {
    return (
        <div className="min-h-screen bg-stone-50 text-stone-900">
            <header className="mx-auto max-w-3xl px-4 py-5 sm:px-6">
                <Wordmark />
            </header>
            <main className="mx-auto max-w-3xl px-4 pb-16 sm:px-6">
                <h1 className="text-3xl font-semibold tracking-tight">{title}</h1>
                <p className="mt-2 text-sm text-stone-500">Last updated {LEGAL.updated}</p>
                {LEGAL.draft && (
                    <p className="mt-4 rounded-md bg-amber-50 px-4 py-3 text-sm text-amber-950 ring-1 ring-amber-300">
                        Draft under review. Not yet in effect.
                    </p>
                )}
                <div className="mt-8 space-y-6 text-sm leading-relaxed text-stone-700 [&_h2]:mb-2 [&_h2]:text-base [&_h2]:font-semibold [&_h2]:text-stone-900 [&_li]:mt-1 [&_ul]:list-disc [&_ul]:pl-5">
                    {children}
                </div>
            </main>
            <SiteFooter />
        </div>
    );
}
