import type { ReactNode } from 'react';

import type { Severity } from './types';

type Tone = Severity | 'neutral';

const tones: Record<Tone, string> = {
    neutral: 'bg-stone-100 text-stone-700 ring-stone-300',
    info: 'bg-sky-50 text-sky-800 ring-sky-200',
    concern: 'bg-amber-50 text-amber-900 ring-amber-300',
    blocker: 'bg-red-50 text-red-800 ring-red-300',
};

/** (ai) A small label. Severity tones are the only colours that mean something; everything else is neutral. */
export function Badge({ tone = 'neutral', children }: { tone?: Tone; children: ReactNode }) {
    return (
        <span className={`inline-flex items-center rounded px-1.5 py-0.5 text-xs font-medium ring-1 ${tones[tone]}`}>
            {children}
        </span>
    );
}
