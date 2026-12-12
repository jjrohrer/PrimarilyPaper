import type { ReactNode } from 'react';

/**
 * (ai) A plain data table: header cells on top, rows separated by fine rules, scrolls sideways on phones. `wide`
 * lists columns shown only from the sm breakpoint; their cells take `hidden sm:table-cell`, and the row shows that
 * information in its first cell on a phone instead (A11Y-54).
 */
export function Table({ head, wide = [], children }: { head: string[]; wide?: number[]; children: ReactNode }) {
    return (
        <div className="relative overflow-x-auto rounded-lg border border-line bg-surface">
            <table className="w-full text-left text-sm">
                <thead className="border-b border-line bg-surface-muted text-ink-2">
                    <tr>
                        {head.map((cell, index) => (
                            <th
                                key={index}
                                scope="col"
                                className={`px-3 py-2 font-medium ${wide.includes(index) ? 'hidden sm:table-cell' : ''}`}
                            >
                                {cell || <span className="sr-only">Actions</span>}
                            </th>
                        ))}
                    </tr>
                </thead>
                <tbody className="divide-y divide-line-soft">{children}</tbody>
            </table>
        </div>
    );
}
