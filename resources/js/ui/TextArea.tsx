import type { TextareaHTMLAttributes } from 'react';

interface Props extends TextareaHTMLAttributes<HTMLTextAreaElement> {
    label: string;
    name: string;
    error?: string;
}

/** (ai) TextField for several lines: comments and notes. Same label and error placement. */
export function TextArea({ label, name, error, rows = 3, ...props }: Props) {
    return (
        <label className="block">
            <span className="text-sm font-medium text-stone-700">{label}</span>
            <textarea
                {...props}
                name={name}
                rows={rows}
                className="mt-1 block w-full rounded-md border border-stone-300 bg-white px-3 py-2 text-base focus:border-stone-500 focus:ring-2 focus:ring-stone-200 focus:outline-none"
            />
            {error && <span className="mt-1 block text-sm text-red-700">{error}</span>}
        </label>
    );
}
