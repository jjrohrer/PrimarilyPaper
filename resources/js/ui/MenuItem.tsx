import type { ButtonHTMLAttributes, ReactNode } from 'react';

/**
 * (ai) One choice in a menu or a suggestion list: a full-width row that fills on hover. `active` marks the row the
 * arrow keys are on; `shortcut` shows its key on the right; the danger tone is for Delete.
 */
export function MenuItem({
    tone = 'neutral',
    active = false,
    shortcut,
    className = '',
    children,
    type = 'button',
    ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & {
    tone?: 'neutral' | 'danger';
    active?: boolean;
    shortcut?: string;
    children: ReactNode;
}) {
    return (
        <button
            {...props}
            type={type}
            className={`flex w-full items-center justify-between gap-3 px-3 py-1.5 text-left hover:bg-surface-muted ${active ? 'bg-surface-muted' : ''} ${tone === 'danger' ? 'text-danger-ink' : ''} ${className}`}
        >
            <span className="min-w-0 truncate">{children}</span>
            {shortcut && <kbd className="font-sans text-xs text-ink-faint">{shortcut}</kbd>}
        </button>
    );
}
