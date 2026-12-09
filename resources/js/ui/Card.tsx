import type { ReactNode } from 'react';

interface Props {
    title?: ReactNode;
    /** (ai) Beside the title, such as an Edit button that opens a Modal. */
    action?: ReactNode;
    children: ReactNode;
    muted?: boolean;
}

/** (ai) A bordered panel. Muted cards sit back so attention goes to the ones that matter. */
export function Card({ title, action, children, muted = false }: Props) {
    return (
        <section
            className={`rounded-lg border p-4 ${muted ? 'border-line-soft bg-surface-muted/60' : 'border-line bg-surface'}`}
        >
            {(title || action) && (
                <div className="mb-2 flex items-center justify-between gap-3">
                    {title && <h2 className="text-sm font-semibold text-ink-2">{title}</h2>}
                    {action}
                </div>
            )}
            {children}
        </section>
    );
}
