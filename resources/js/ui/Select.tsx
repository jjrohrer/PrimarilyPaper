import { useId, type ReactNode, type SelectHTMLAttributes } from 'react';

/** (ai) A labelled drop-down. Same label, hint and error placement as TextField. */
export function Select({
    label,
    labelHidden = false,
    hint,
    error,
    className = '',
    compact = false,
    children,
    ...props
}: SelectHTMLAttributes<HTMLSelectElement> & {
    label: string;
    labelHidden?: boolean;
    hint?: ReactNode;
    error?: string;
    /** (ai) Small, inline in a row of text (a change's "Replaces" picker). */
    compact?: boolean;
    children: ReactNode;
}) {
    const generated = useId();
    const id = props.id ?? generated;
    return (
        <div className={`${compact ? 'inline-block' : 'block'} ${className}`}>
            <label htmlFor={id} className={labelHidden ? 'sr-only' : 'text-sm font-medium text-ink-2'}>
                {label}
            </label>
            {/* (ai) Drawn like TextField (border, radius, our chevron) rather than the browser's own control. */}
            <span className={`relative ${compact ? 'inline-block' : 'mt-1 block'}`}>
                <select
                    {...props}
                    id={id}
                    aria-invalid={error ? true : undefined}
                    aria-describedby={
                        [hint && `${id}-hint`, error && `${id}-error`].filter(Boolean).join(' ') || undefined
                    }
                    className={`block cursor-pointer appearance-none rounded-md border bg-surface focus:border-accent focus:ring-1 focus:ring-accent focus:outline-none disabled:cursor-default ${compact ? 'py-1.5 pr-8 pl-3 text-sm' : 'w-full py-2 pr-10 pl-3 text-base'} ${error ? 'border-danger-ink' : 'border-line-strong'}`}
                >
                    {children}
                </select>
                <svg
                    aria-hidden
                    viewBox="0 0 20 20"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.6"
                    className={`pointer-events-none absolute top-1/2 size-4 -translate-y-1/2 text-ink-3 ${compact ? 'right-2' : 'right-3'}`}
                >
                    <path d="m6 8 4 4 4-4" />
                </svg>
            </span>
            {hint && (
                <p id={`${id}-hint`} className="mt-1 block text-sm text-ink-3">
                    {hint}
                </p>
            )}
            {error && (
                <p id={`${id}-error`} className="mt-1 block text-sm text-danger-ink">
                    {error}
                </p>
            )}
        </div>
    );
}
