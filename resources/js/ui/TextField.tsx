import type { InputHTMLAttributes } from 'react';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    name: string;
    error?: string;
}

/** (ai) A labelled input with its validation error underneath. 16px text so phones don't zoom. */
export function TextField({ label, name, error, ...props }: Props) {
    return (
        <label className="block">
            <span className="text-sm font-medium text-stone-700">{label}</span>
            <input
                {...props}
                name={name}
                className="mt-1 block w-full rounded-md border border-stone-300 bg-white px-3 py-2 text-base read-only:bg-stone-100 focus:border-stone-500 focus:ring-2 focus:ring-stone-200 focus:outline-none"
            />
            {error && <span className="mt-1 block text-sm text-red-700">{error}</span>}
        </label>
    );
}
