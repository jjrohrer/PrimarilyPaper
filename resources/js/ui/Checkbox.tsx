import { useId, type InputHTMLAttributes, type ReactNode } from 'react';

/**
 * (ai) A checkbox and its label on one line; the whole line is clickable. Consent boxes are never ticked in
 * advance, and the label says what ticking means ("I have read version 1.1").
 */
export function Checkbox({
    label,
    hint,
    className = '',
    ...props
}: Omit<InputHTMLAttributes<HTMLInputElement>, 'type'> & { label: ReactNode; hint?: ReactNode }) {
    const hintId = useId();
    return (
        <div className={className}>
            <label className="flex cursor-pointer items-start gap-2 text-sm text-ink">
                <input
                    {...props}
                    type="checkbox"
                    aria-describedby={hint ? hintId : undefined}
                    className="mt-0.5 size-4 shrink-0 accent-action"
                />
                <span>{label}</span>
            </label>
            {hint && (
                <p id={hintId} className="ml-6 text-sm text-ink-3">
                    {hint}
                </p>
            )}
        </div>
    );
}

/** (ai) One of a few choices in a list, with the same layout as Checkbox. */
export function Radio({
    label,
    hint,
    className = '',
    ...props
}: Omit<InputHTMLAttributes<HTMLInputElement>, 'type'> & { label: ReactNode; hint?: ReactNode }) {
    return (
        <label className={`flex cursor-pointer items-start gap-2 text-sm text-ink ${className}`}>
            <input {...props} type="radio" className="mt-0.5 size-4 shrink-0 accent-action" />
            <span>
                {label}
                {hint && <span className="text-ink-3"> {hint}</span>}
            </span>
        </label>
    );
}
