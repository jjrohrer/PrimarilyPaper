import type { ReactNode } from 'react';

/** (ai) Read-only data as label and value pairs: how settings pages show what's saved before anyone edits it. */
export function DetailList({ items }: { items: { label: string; value: ReactNode }[] }) {
    return (
        <dl className="divide-y divide-stone-100 text-sm">
            {items.map((item) => (
                <div key={item.label} className="grid grid-cols-[8rem_minmax(0,1fr)] gap-3 py-2 first:pt-0 last:pb-0">
                    <dt className="text-stone-500">{item.label}</dt>
                    <dd className="min-w-0 break-words text-stone-900">{item.value}</dd>
                </div>
            ))}
        </dl>
    );
}
