import type { ReactNode } from 'react';

export type CalloutTone = 'success' | 'warning' | 'danger' | 'info' | 'neutral';

const tones: Record<CalloutTone, string> = {
    success: 'border-success-line bg-success-soft text-success-ink',
    warning: 'border-warning-line bg-warning-soft text-warning-ink',
    danger: 'border-danger-line bg-danger-soft text-danger-ink',
    info: 'border-info-line bg-info-soft text-info-ink',
    neutral: 'border-line bg-surface-muted text-ink',
};

/**
 * (ai) A block that answers a question and says what to do next. The title is the answer in plain words; the body
 * gives the evidence. Tone follows meaning: success is genuine and done, warning is look closer, danger is don't rely
 * on it, neutral is we don't know.
 */
export function Callout({
    tone = 'neutral',
    title,
    children,
    className = '',
}: {
    tone?: CalloutTone;
    title: ReactNode;
    children?: ReactNode;
    className?: string;
}) {
    return (
        <div role="status" className={`rounded-lg border p-4 ${tones[tone]} ${className}`}>
            <p className="font-semibold">{title}</p>
            {children && <div className="mt-1 space-y-2 text-sm text-ink">{children}</div>}
        </div>
    );
}
