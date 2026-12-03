import type { ReactNode } from 'react';

/**
 * (ai) A use of a defined term on screen: medium weight, a soft blue and a dotted underline, so it reads as "click
 * to expand" rather than "go somewhere". On paper the same words are plain Initial Caps.
 */
export function DefinedTerm({
    children,
    open = false,
    onClick,
}: {
    children: ReactNode;
    open?: boolean;
    onClick?: () => void;
}) {
    return (
        <button
            type="button"
            aria-expanded={open}
            onClick={(event) => {
                event.stopPropagation();
                onClick?.();
            }}
            className={`rounded-sm font-medium text-indigo-600 underline decoration-indigo-400 decoration-dotted decoration-1 underline-offset-4 hover:text-indigo-800 hover:decoration-indigo-600 ${open ? 'bg-indigo-50' : ''}`}
        >
            {children}
        </button>
    );
}
