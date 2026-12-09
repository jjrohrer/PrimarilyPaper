import { Link } from '@inertiajs/react';
import type { ButtonHTMLAttributes, ReactNode, Ref } from 'react';

type Variant = 'primary' | 'secondary' | 'quiet' | 'danger';

const variants: Record<Variant, string> = {
    primary: 'bg-action text-on-action hover:bg-action-hover',
    secondary: 'bg-surface text-ink ring-1 ring-line hover:bg-surface-muted',
    quiet: 'text-ink-2 hover:bg-surface-muted hover:text-ink',
    danger: 'bg-surface text-danger-ink ring-1 ring-danger-line hover:bg-danger-soft',
};

const shape =
    'inline-flex min-h-9 items-center justify-center gap-2 rounded-md px-3 py-1.5 text-sm font-medium pointer-coarse:min-h-11 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent';

/**
 * (ai) The only button. Primary for the one main action on a screen, quiet for Cancel and dismissals, danger for
 * anything destructive. `processing` disables it and shows a spinner while a form submits.
 */
export function Button({
    variant = 'primary',
    processing = false,
    disabled,
    className = '',
    children,
    ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & {
    variant?: Variant;
    processing?: boolean;
    ref?: Ref<HTMLButtonElement>;
}) {
    return (
        <button
            {...props}
            disabled={disabled || processing}
            aria-busy={processing || undefined}
            className={`${shape} disabled:opacity-50 ${variants[variant]} ${className}`}
        >
            {processing && <Spinner />}
            {children}
        </button>
    );
}

/** (ai) A link that looks like a Button, for actions that go to another page (sign up, sign in). */
export function LinkButton({
    href,
    variant = 'primary',
    children,
}: {
    href: string;
    variant?: Exclude<Variant, 'danger'>;
    children: ReactNode;
}) {
    return (
        <Link href={href} className={`${shape} ${variants[variant]}`}>
            {children}
        </Link>
    );
}

function Spinner() {
    return (
        <svg aria-hidden viewBox="0 0 16 16" className="size-4 animate-spin motion-reduce:animate-none">
            <circle cx="8" cy="8" r="6" fill="none" stroke="currentColor" strokeOpacity="0.3" strokeWidth="2" />
            <path d="M14 8a6 6 0 0 0-6-6" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" />
        </svg>
    );
}
