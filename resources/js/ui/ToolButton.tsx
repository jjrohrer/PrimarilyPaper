import type { ButtonHTMLAttributes, ReactNode, Ref } from 'react';

const tones = {
    quiet: 'text-ink-3 hover:text-ink',
    strong: 'font-medium text-ink-2 hover:text-ink',
    faint: 'text-ink-faint hover:text-ink-2',
    danger: 'text-ink-faint hover:text-danger-ink',
};

/**
 * (ai) A small control on an editing surface: a clause's drag handle, its history toggle, the Save and Cancel on the
 * floating bar. Smaller and quieter than a Button so the text stays the focus; `className` is for placement and
 * show-on-hover only.
 */
export function ToolButton({
    tone = 'quiet',
    className = '',
    children,
    type = 'button',
    ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & {
    tone?: keyof typeof tones;
    children: ReactNode;
    ref?: Ref<HTMLButtonElement>;
}) {
    return (
        <button
            {...props}
            type={type}
            className={`rounded-sm px-1 text-xs focus-visible:outline-2 focus-visible:outline-accent ${tones[tone]} ${className}`}
        >
            {children}
        </button>
    );
}
