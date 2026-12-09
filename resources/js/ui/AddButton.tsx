import type { ButtonHTMLAttributes, ReactNode } from 'react';

/** (ai) The dashed row at the end of a list that adds one more ("+ Add change", "+ Add field"). */
export function AddButton({
    children,
    className = '',
    type = 'button',
    ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & { children: ReactNode }) {
    return (
        <button
            {...props}
            type={type}
            className={`w-full rounded-lg border border-dashed border-line px-4 py-3 text-sm text-ink-2 hover:border-ink-faint hover:bg-surface hover:text-ink focus-visible:outline-2 focus-visible:outline-accent ${className}`}
        >
            + {children}
        </button>
    );
}
