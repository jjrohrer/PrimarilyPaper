import type { ReactNode } from 'react';

interface Props {
    title?: ReactNode;
    /** (ai) Beside the title, such as an Edit button that opens a Modal. */
    action?: ReactNode;
    children: ReactNode;
    muted?: boolean;
    /** (ai) The heading level: 3 for cards listed under a section's own h2 (A11Y-10). */
    level?: 2 | 3;
}

/** (ai) A bordered panel. Muted cards sit back so attention goes to the ones that matter. */
export function Card({ title, action, children, muted = false, level = 2 }: Props) {
    const Heading = level === 3 ? 'h3' : 'h2';
    return (
        <section
            className={`rounded-lg border p-4 ${muted ? 'border-line-soft bg-surface-muted/60' : 'border-line bg-surface'}`}
        >
            {(title || action) && (
                <div className="mb-2 flex items-center justify-between gap-3">
                    {title && <Heading className="text-sm font-semibold text-ink-2">{title}</Heading>}
                    {action}
                </div>
            )}
            {children}
        </section>
    );
}
