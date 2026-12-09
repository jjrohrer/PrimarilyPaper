import type { ReactNode } from 'react';

/** (ai) Read-only data as label and value pairs: how settings pages show what's saved before anyone edits it. */
export function DetailList({ items }: { items: { label: string; value: ReactNode }[] }) {
    return (
        <dl className="divide-y divide-line-soft text-sm">
            {items.map((item) => (
                <div key={item.label} className="grid grid-cols-[8rem_minmax(0,1fr)] gap-3 py-2 first:pt-0 last:pb-0">
                    <dt className="text-ink-3">{item.label}</dt>
                    <dd className="min-w-0 break-words text-ink">{item.value}</dd>
                </div>
            ))}
        </dl>
    );
}
