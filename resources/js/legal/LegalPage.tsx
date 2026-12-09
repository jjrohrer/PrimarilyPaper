import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { SiteFooter, Wordmark } from '../ui';
import { LEGAL } from './details';

/** (ai) The frame for Terms, Privacy and Contact: wordmark, title, the draft notice while there is one, and the footer. */
export function LegalPage({ title, children }: { title: string; children: ReactNode }) {
    return (
        <div className="min-h-screen bg-paper text-ink">
            <Head title={title} />
            <header className="mx-auto max-w-3xl px-4 py-5 sm:px-6">
                <Wordmark />
            </header>
            <main className="mx-auto max-w-3xl px-4 pb-16 sm:px-6">
                <h1 className="text-3xl font-semibold tracking-tight">{title}</h1>
                <p className="mt-2 text-sm text-ink-3">Last updated {LEGAL.updated}</p>
                {LEGAL.draft && (
                    <p className="mt-4 rounded-md bg-warning-soft px-4 py-3 text-sm text-warning-ink ring-1 ring-warning-line">
                        Draft under review. Not yet in effect.
                    </p>
                )}
                <div className="mt-8 space-y-6 text-sm leading-relaxed text-ink-2 [&_h2]:mb-2 [&_h2]:text-base [&_h2]:font-semibold [&_h2]:text-ink [&_li]:mt-1 [&_ul]:list-disc [&_ul]:pl-5">
                    {children}
                </div>
            </main>
            <SiteFooter />
        </div>
    );
}
