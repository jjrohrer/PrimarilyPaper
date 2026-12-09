import { useState } from 'react';

import type { Block } from './AgreementEditor';

/** (ai) A field's value as plain text (fields hold text only; references belong in clauses). */
export function fieldValue(field: Block): string {
    return field.content.map((span) => (span.type === 'text' ? span.text : '')).join('');
}

/** (ai) The tree with its Cover Page fields put back straight after the title, where templates keep them. */
/**
 * (ai) The whole agreement in reading order: the title, the Cover Page, the Changes, then the standard terms (with the
 * publisher's credit last). Changes sit right after the Cover Page, as on Common Paper's own cover pages, so a reader
 * meets them before the terms they change. Versions saved before this order keep theirs (and their fingerprints).
 */
export function withFields(body: Block[], fields: Block[]): Block[] {
    const title = body.findIndex((block) => block.kind === 'title');
    const rest = body.slice(title + 1);
    const changes = rest.filter((block) => block.kind === 'change');
    const terms = rest.filter((block) => block.kind !== 'change');
    return [...body.slice(0, title + 1), ...fields, ...changes, ...terms];
}

interface Props {
    fields: Block[];
    /** (ai) Read-only, as on the printout. */
    locked?: boolean;
    /** (ai) Without its own title and explanation, when a part heading above already gives them. */
    bare?: boolean;
    onChange: (fields: Block[], summary: string) => void;
}

/**
 * (ai) The Cover Page: the values the standard terms refer to by name (parties, dates, Governing Law…). Each is a
 * `field` block, so it is versioned, hashed, reviewed and suggested like any clause. Values save when you leave the
 * box; a name can be added for terms a blank agreement needs.
 */
/**
 * (ai) What to write in the common Cover Page fields, with an example: a usability test found "Party 1" and
 * "Governing Law" meant nothing to a founder hiring their first employee.
 */
const HINTS: [RegExp, string][] = [
    [/notice address/i, 'Email or postal address where this party receives notices under the agreement.'],
    [
        /^party \d|^provider$|^customer$|^company$|^employee$/i,
        'The full legal name of the person or company, e.g. “Lumen Labs, Inc.” or “Sam Ortiz”.',
    ],
    [
        /purpose/i,
        'Why confidential information is being shared, e.g. “evaluating a potential supply agreement between the parties”.',
    ],
    [/effective date/i, 'When the agreement starts, e.g. “January 5, 2027”, or “the date of the last signature”.'],
    [/governing law/i, 'The state or country whose law applies, e.g. “California”.'],
    [/jurisdiction/i, 'Where disputes are heard: the place only, e.g. “San Francisco County, California”.'],
    [/term of confidentiality/i, 'How long information remains confidential after the agreement ends.'],
    [/term$/i, 'How long the agreement lasts, e.g. “1 year from the Effective Date”.'],
];

function hint(heading: string | null | undefined): string | null {
    return HINTS.find(([pattern]) => pattern.test(heading ?? ''))?.[1] ?? null;
}

/** (ai) "2027-01-05" from a date picker as "January 5, 2027", the way agreements write dates. */
function longDate(iso: string): string {
    const [year, month, day] = iso.split('-').map(Number);
    if (!year || !month || !day) return '';
    return new Date(Date.UTC(year, month - 1, day)).toLocaleDateString('en-US', {
        year: 'numeric',
        month: 'long',
        day: 'numeric',
        timeZone: 'UTC',
    });
}

export function CoverPage({ fields, locked = false, bare = false, onChange }: Props) {
    const [adding, setAdding] = useState(false);
    const filled = fields.filter((field) => fieldValue(field).trim() !== '').length;

    if (fields.length === 0 && locked) return null;

    const set = (id: string, value: string) => {
        const field = fields.find((each) => each.id === id);
        if (!field || fieldValue(field) === value) return;
        const next = fields.map((each) =>
            each.id === id ? { ...each, content: value ? [{ type: 'text' as const, text: value }] : [] } : each,
        );
        onChange(next, value ? `Cover Page: ${field.heading} set` : `Cover Page: ${field.heading} cleared`);
    };

    const add = (name: string) => {
        const heading = name.trim().replace(/\.+$/, '');
        setAdding(false);
        if (!heading) return;
        onChange(
            [
                ...fields,
                { id: `cover-${crypto.randomUUID().slice(0, 8)}`, kind: 'field', heading, content: [], children: [] },
            ],
            `Cover Page: added ${heading}`,
        );
    };

    const remove = (field: Block) => {
        // (ai) The ✕ looked like "clear this box"; removing a field the terms refer to deserves a second thought.
        if (
            !window.confirm(
                `Remove the “${field.heading}” field from the Cover Page? The terms refer to it by name. To empty it instead, just delete its text.`,
            )
        )
            return;
        onChange(
            fields.filter((each) => each.id !== field.id),
            `Cover Page: removed ${field.heading}`,
        );
    };

    return (
        <section
            aria-labelledby={bare ? undefined : 'cover-page'}
            className="mb-6 rounded-lg border border-stone-200 bg-white p-5"
        >
            {!bare && (
                <div className="mb-3 flex items-baseline justify-between gap-3">
                    <h2 id="cover-page" className="font-semibold">
                        Cover Page
                    </h2>
                    {fields.length > 0 && (
                        <p className={`text-xs ${filled < fields.length ? 'text-amber-700' : 'text-stone-500'}`}>
                            {filled} of {fields.length} filled in
                        </p>
                    )}
                </div>
            )}
            {!locked && !bare && (
                <p className="mb-4 text-sm text-stone-600">
                    The terms below refer to these by name (&ldquo;the Governing Law&rdquo;, &ldquo;the Effective
                    Date&rdquo;). Each change is saved as a draft, like any edit.
                </p>
            )}
            <dl className="space-y-3">
                {fields.map((field) => (
                    <div key={field.id} className="grid gap-1 sm:grid-cols-[12rem_minmax(0,1fr)] sm:gap-4">
                        <dt className="pt-2 text-sm font-medium text-stone-700">
                            <label htmlFor={`field-${field.id}`}>{field.heading}</label>
                        </dt>
                        <dd className="flex items-start gap-2">
                            {locked ? (
                                <p className="pt-2 text-sm">
                                    {fieldValue(field) || <span className="text-amber-700">Not filled in</span>}
                                </p>
                            ) : (
                                <>
                                    <div className="min-w-0 flex-1">
                                        <textarea
                                            id={`field-${field.id}`}
                                            rows={1}
                                            defaultValue={fieldValue(field)}
                                            placeholder="Not filled in yet"
                                            aria-describedby={hint(field.heading) ? `hint-${field.id}` : undefined}
                                            onBlur={(event) => set(field.id, event.target.value.trim())}
                                            className="block min-h-10 w-full resize-y rounded-md [field-sizing:content] border border-stone-300 px-3 py-2 text-base placeholder:text-amber-700/70 focus:border-stone-500 focus:ring-2 focus:ring-stone-200 focus:outline-none"
                                        />
                                        {hint(field.heading) && (
                                            <p id={`hint-${field.id}`} className="mt-1 text-xs text-stone-500">
                                                {hint(field.heading)}
                                            </p>
                                        )}
                                        {/date/i.test(field.heading ?? '') && (
                                            <label className="mt-1 inline-flex items-center gap-2 text-xs text-stone-600">
                                                Pick a date:
                                                <input
                                                    type="date"
                                                    className="rounded border border-stone-300 px-1 py-0.5"
                                                    onChange={(event) => {
                                                        const value = longDate(event.target.value);
                                                        if (!value) return;
                                                        const box = document.getElementById(
                                                            `field-${field.id}`,
                                                        ) as HTMLTextAreaElement | null;
                                                        if (box) box.value = value;
                                                        set(field.id, value);
                                                    }}
                                                />
                                            </label>
                                        )}
                                    </div>
                                    <button
                                        type="button"
                                        aria-label={`Remove the ${field.heading} field`}
                                        title={`Remove the ${field.heading} field (asks first)`}
                                        onClick={() => remove(field)}
                                        className="px-1 pt-2 text-stone-400 hover:text-red-700"
                                    >
                                        ✕
                                    </button>
                                </>
                            )}
                        </dd>
                    </div>
                ))}
            </dl>
            {!locked &&
                (adding ? (
                    <form
                        className="mt-4 flex gap-2"
                        onSubmit={(event) => {
                            event.preventDefault();
                            add(new FormData(event.currentTarget).get('name') as string);
                        }}
                    >
                        <input
                            name="name"
                            autoFocus
                            placeholder="Name, e.g. Governing Law"
                            aria-label="Field name"
                            className="block w-64 rounded-md border border-stone-300 px-3 py-2 text-base"
                        />
                        <button type="submit" className="rounded-md bg-stone-900 px-3 py-2 text-sm text-white">
                            Add
                        </button>
                        <button type="button" onClick={() => setAdding(false)} className="px-2 text-sm underline">
                            Cancel
                        </button>
                    </form>
                ) : (
                    <button
                        type="button"
                        onClick={() => setAdding(true)}
                        className="mt-4 text-sm text-stone-600 underline hover:text-stone-900"
                    >
                        + Add field
                    </button>
                ))}
        </section>
    );
}
