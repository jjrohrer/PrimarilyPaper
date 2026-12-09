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
            <select
                {...props}
                id={id}
                aria-invalid={error ? true : undefined}
                aria-describedby={[hint && `${id}-hint`, error && `${id}-error`].filter(Boolean).join(' ') || undefined}
                className={`block rounded-md border bg-surface focus:border-accent focus:ring-1 focus:ring-accent focus:outline-none ${compact ? 'px-2 py-1 text-sm' : 'mt-1 w-full px-3 py-2 text-base'} ${error ? 'border-danger-ink' : 'border-line-strong'}`}
            >
                {children}
            </select>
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
