import type { ReactNode } from 'react';

/** (ai) What an empty list shows: what will appear here, and the one action that puts something there. */
export function EmptyState({ title, children, action }: { title: string; children?: ReactNode; action?: ReactNode }) {
    return (
        <div className="rounded-lg border border-dashed border-line bg-surface px-6 py-10 text-center">
            <p className="font-medium text-ink">{title}</p>
            {children && <p className="mx-auto mt-1 max-w-prose text-sm text-ink-3">{children}</p>}
            {action && <div className="mt-4">{action}</div>}
        </div>
    );
}
