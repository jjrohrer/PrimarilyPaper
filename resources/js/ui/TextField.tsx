import { useId, type InputHTMLAttributes, type ReactNode } from 'react';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    name: string;
    error?: string;
    hint?: ReactNode;
    /** (ai) Keep the label for screen readers only, where the row already says what the box is for. */
    labelHidden?: boolean;
}

/** (ai) A labelled input with an optional hint and its validation error underneath. 16px text so phones don't zoom. */
export function TextField({ label, name, error, hint, labelHidden = false, className = '', ...props }: Props) {
    const id = useId();
    const described = [hint && `${id}-hint`, error && `${id}-error`].filter(Boolean).join(' ') || undefined;
    return (
        <label className={`block ${className}`}>
            <span className={labelHidden ? 'sr-only' : 'text-sm font-medium text-ink-2'}>{label}</span>
            <input
                {...props}
                name={name}
                aria-invalid={error ? true : undefined}
                aria-describedby={described}
                className={`mt-1 block w-full rounded-md border bg-surface px-3 py-2 text-base read-only:bg-surface-muted focus:border-accent focus:ring-2 focus:ring-accent-line focus:outline-none ${error ? 'border-danger-line' : 'border-line'}`}
            />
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
