import type { InputHTMLAttributes, ReactNode } from 'react';

/** (ai) One of a few choices shown side by side, each with a title and a line saying what it means. */
export function RadioCard({
    title,
    hint,
    className = '',
    ...props
}: Omit<InputHTMLAttributes<HTMLInputElement>, 'type' | 'title'> & { title: ReactNode; hint?: ReactNode }) {
    return (
        <label
            className={`block cursor-pointer rounded-md border px-3 py-2 text-sm has-checked:border-accent has-checked:bg-accent-soft has-focus-visible:ring-2 has-focus-visible:ring-accent-line border-line-strong ${className}`}
        >
            <input {...props} type="radio" className="mr-2 accent-action" />
            <span className="font-medium">{title}</span>
            {hint && <span className="mt-0.5 block text-xs text-ink-3">{hint}</span>}
        </label>
    );
}
