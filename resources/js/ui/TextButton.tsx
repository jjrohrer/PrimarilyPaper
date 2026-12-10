import { Link } from '@inertiajs/react';
import type { ButtonHTMLAttributes, ReactNode } from 'react';

const look =
    'cursor-pointer text-ink-2 underline underline-offset-2 hover:text-ink disabled:cursor-default disabled:opacity-50 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent after:absolute after:inset-x-0 after:top-1/2 after:h-11 after:-translate-y-1/2 pointer-fine:after:hidden';

const tones = { neutral: '', danger: 'hover:text-danger-ink' };

/**
 * (ai) A small action drawn as underlined text, for rows and sentences where a Button would shout ("Send a
 * reminder", "Show all"). With `href` it is an Inertia link that looks the same. On touch screens the hit area is
 * 44px tall without changing how it looks.
 */
export function TextButton({
    href,
    tone = 'neutral',
    className = '',
    children,
    type = 'button',
    ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & {
    href?: string;
    tone?: keyof typeof tones;
    children: ReactNode;
}) {
    // (ai) `relative` anchors the touch hit area; a caller that positions the button (absolute) supplies its own.
    const position = /(^|\s)(absolute|fixed|sticky)(\s|$)/.test(className) ? '' : 'relative';
    const classes = `${position} ${look} ${tones[tone]} ${className}`;
    if (href) {
        return (
            <Link href={href} className={classes}>
                {children}
            </Link>
        );
    }
    return (
        <button {...props} type={type} className={classes}>
            {children}
        </button>
    );
}
