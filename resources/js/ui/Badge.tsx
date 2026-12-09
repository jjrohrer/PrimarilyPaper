import type { ReactNode } from 'react';

import type { Severity } from './types';

type Tone = Severity | 'neutral' | 'success' | 'warning' | 'danger';

const tones: Record<Tone, string> = {
    neutral: 'bg-surface-muted text-ink-2 ring-line',
    info: 'bg-info-soft text-info-ink ring-info-line',
    concern: 'bg-warning-soft text-warning-ink ring-warning-line',
    blocker: 'bg-danger-soft text-danger-ink ring-danger-line',
    success: 'bg-success-soft text-success-ink ring-success-line',
    warning: 'bg-warning-soft text-warning-ink ring-warning-line',
    danger: 'bg-danger-soft text-danger-ink ring-danger-line',
};

/**
 * (ai) A small label. Only the status tones are coloured (success done, warning needs a look, danger blocks, info
 * worth knowing; `concern` and `blocker` are the editor's names for warning and danger); everything else is neutral.
 */
export function Badge({ tone = 'neutral', children }: { tone?: Tone; children: ReactNode }) {
    return (
        <span className={`inline-flex items-center rounded-sm px-1.5 py-0.5 text-xs font-medium ring-1 ${tones[tone]}`}>
            {children}
        </span>
    );
}
