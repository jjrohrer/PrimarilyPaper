import { useId, type ReactNode, type TextareaHTMLAttributes } from 'react';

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
    ...props
}: Props) {
    const id = useId();
    return (
        <label className={`block ${className}`}>
            <span className={labelHidden ? 'sr-only' : 'text-sm font-medium text-ink-2'}>{label}</span>
            <textarea
                {...props}
                name={name}
                rows={rows}
                aria-invalid={error ? true : undefined}
                aria-describedby={[hint && `${id}-hint`, error && `${id}-error`].filter(Boolean).join(' ') || undefined}
                className={`block w-full rounded-md border bg-surface px-3 py-2 text-base placeholder:text-ink-faint focus:border-accent focus:ring-2 focus:ring-accent-line focus:outline-none ${labelHidden ? '' : 'mt-1'} ${autoGrow ? 'field-sizing-content min-h-10 resize-y' : ''} ${error ? 'border-danger-line' : 'border-line'}`}
            />
            {hint && (
                <span id={`${id}-hint`} className="mt-1 block text-xs text-ink-3">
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
