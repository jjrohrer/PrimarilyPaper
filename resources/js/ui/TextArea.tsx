import { useId, type ReactNode, type TextareaHTMLAttributes } from 'react';

import { autofill } from './autofill';

interface Props extends TextareaHTMLAttributes<HTMLTextAreaElement> {
    label: string;
    name?: string;
    error?: string;
    hint?: ReactNode;
    labelHidden?: boolean;
    /** (ai) Grow with the text instead of scrolling (Cover Page values). */
    autoGrow?: boolean;
}

/** (ai) TextField for several lines: comments and notes. Same label, hint and error placement. */
export function TextArea({
    label,
    name,
    error,
    hint,
    labelHidden = false,
    autoGrow = false,
    rows = 3,
    className = '',
    autoComplete,
    ...props
}: Props) {
    const generated = useId();
    const id = props.id ?? generated;
    return (
        <div className={`block ${className}`}>
            <label htmlFor={id} className={labelHidden ? 'sr-only' : 'text-sm font-medium text-ink-2'}>
                {label}
            </label>
            <textarea
                {...props}
                {...autofill(autoComplete)}
                id={id}
                name={name}
                rows={rows}
                aria-invalid={error ? true : undefined}
                aria-describedby={[hint && `${id}-hint`, error && `${id}-error`].filter(Boolean).join(' ') || undefined}
                className={`block w-full rounded-md border bg-surface px-3 py-2 text-base placeholder:text-ink-3 focus:border-accent focus:ring-1 focus:ring-accent focus:outline-none ${labelHidden ? '' : 'mt-1'} ${autoGrow ? 'field-sizing-content min-h-10 resize-y' : ''} ${error ? 'border-danger-ink' : 'border-line-strong'}`}
            />
            {hint && (
                <p id={`${id}-hint`} className="mt-1 block text-xs text-ink-3">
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
