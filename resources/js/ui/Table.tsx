import type { ReactNode } from 'react';

/** (ai) A plain data table: header cells on top, rows separated by fine rules, scrolls sideways on phones. */
export function Table({ head, children }: { head: string[]; children: ReactNode }) {
    return (
        <div className="overflow-x-auto rounded-lg border border-stone-300 bg-white">
            <table className="w-full text-left text-sm">
                <thead className="border-b border-stone-300 bg-stone-100 text-stone-600">
                    <tr>
                        {head.map((cell) => (
                            <th key={cell} className="px-3 py-2 font-medium">
                                {cell}
                            </th>
                        ))}
                    </tr>
                </thead>
                <tbody className="divide-y divide-stone-200">{children}</tbody>
            </table>
        </div>
    );
}
