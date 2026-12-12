import { useId, type InputHTMLAttributes, type ReactNode } from 'react';

import { autofill } from './autofill';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    name: string;
    error?: string;
    hint?: ReactNode;
    /** (ai) Keep the label for screen readers only, where the row already says what the box is for. */
    labelHidden?: boolean;
}

/** (ai) A labelled input with an optional hint and its validation error underneath. 16px text so phones don't zoom. */
export function TextField({
    label,
    name,
    error,
    hint,
    labelHidden = false,
    className = '',
    autoComplete,
    ...props
}: Props) {
    const generated = useId();
    const id = props.id ?? generated;
    const described = [hint && `${id}-hint`, error && `${id}-error`].filter(Boolean).join(' ') || undefined;
    return (
        <div className={`block ${className}`}>
            <label htmlFor={id} className={labelHidden ? 'sr-only' : 'text-sm font-medium text-ink-2'}>
                {label}
            </label>
            <input
                {...props}
                {...autofill(autoComplete)}
                id={id}
                name={name}
                aria-invalid={error ? true : undefined}
                aria-describedby={described}
                className={`mt-1 block w-full rounded-md border bg-surface px-3 py-2 text-base read-only:bg-surface-muted focus:border-accent focus:ring-1 focus:ring-accent focus:outline-none ${error ? 'border-danger-ink' : 'border-line-strong'}`}
            />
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
