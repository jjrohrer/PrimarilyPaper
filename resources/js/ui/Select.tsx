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
    const id = useId();
    return (
        <label className={`${compact ? 'inline-block' : 'block'} ${className}`}>
            <span className={labelHidden ? 'sr-only' : 'text-sm font-medium text-ink-2'}>{label}</span>
            <select
                {...props}
                aria-invalid={error ? true : undefined}
                aria-describedby={[hint && `${id}-hint`, error && `${id}-error`].filter(Boolean).join(' ') || undefined}
                className={`block rounded-md border bg-surface focus:border-accent focus:ring-2 focus:ring-accent-line focus:outline-none ${compact ? 'px-2 py-1 text-sm' : 'mt-1 w-full px-3 py-2 text-base'} ${error ? 'border-danger-line' : 'border-line'}`}
            >
                {children}
            </select>
            {hint && (
                <span id={`${id}-hint`} className="mt-1 block text-sm text-ink-3">
                    {hint}
                </span>
            )}
            {error && (
                <span id={`${id}-error`} className="mt-1 block text-sm text-danger-ink">
                    {error}
                </span>
            )}
        </label>
    );
}
