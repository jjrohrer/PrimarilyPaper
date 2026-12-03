/**
 * (ai) Options where exactly one is chosen (Editor / Printout), shown as one control so it's clear they exclude
 * each other: a light track with the chosen option raised in white, like Jutly's mode switches. Use it for views
 * of the same thing; use Buttons for actions.
 */
export function SegmentedControl<T extends string>({
    label,
    options,
    value,
    onChange,
}: {
    /** (ai) Read by screen readers, e.g. "View". */
    label: string;
    options: { value: T; label: string }[];
    value: T;
    onChange: (value: T) => void;
}) {
    return (
        <div role="radiogroup" aria-label={label} className="inline-flex gap-1 rounded-lg bg-stone-200/70 p-1">
            {options.map((option) => {
                const chosen = option.value === value;
                return (
                    <button
                        key={option.value}
                        type="button"
                        role="radio"
                        aria-checked={chosen}
                        tabIndex={chosen ? 0 : -1}
                        onClick={() => onChange(option.value)}
                        onKeyDown={(event) => {
                            const step = event.key === 'ArrowRight' ? 1 : event.key === 'ArrowLeft' ? -1 : 0;
                            if (!step) return;
                            event.preventDefault();
                            const at = options.findIndex((each) => each.value === value);
                            const next = options[(at + step + options.length) % options.length];
                            onChange(next.value);
                            const buttons = event.currentTarget.parentElement?.querySelectorAll('button');
                            buttons?.[options.indexOf(next)]?.focus();
                        }}
                        className={`rounded-md px-3 py-1.5 text-sm font-medium transition ${
                            chosen ? 'bg-white text-stone-900 shadow-sm' : 'text-stone-500 hover:text-stone-800'
                        }`}
                    >
                        {option.label}
                    </button>
                );
            })}
        </div>
    );
}
