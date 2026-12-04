import { useState } from 'react';

import type { Block } from './AgreementEditor';

/** (ai) A field's value as plain text (fields hold text only; references belong in clauses). */
export function fieldValue(field: Block): string {
    return field.content.map((span) => (span.type === 'text' ? span.text : '')).join('');
}

/** (ai) The tree with its Cover Page fields put back straight after the title, where templates keep them. */
export function withFields(body: Block[], fields: Block[]): Block[] {
    const title = body.findIndex((block) => block.kind === 'title');
    return [...body.slice(0, title + 1), ...fields, ...body.slice(title + 1)];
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

    const remove = (field: Block) =>
        onChange(
            fields.filter((each) => each.id !== field.id),
            `Cover Page: removed ${field.heading}`,
        );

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
                                    <textarea
                                        id={`field-${field.id}`}
                                        rows={1}
                                        defaultValue={fieldValue(field)}
                                        placeholder="Not filled in yet"
                                        onBlur={(event) => set(field.id, event.target.value.trim())}
                                        className="block min-h-10 w-full resize-y rounded-md [field-sizing:content] border border-stone-300 px-3 py-2 text-base placeholder:text-amber-700/70 focus:border-stone-500 focus:ring-2 focus:ring-stone-200 focus:outline-none"
                                    />
                                    <button
                                        type="button"
                                        aria-label={`Remove ${field.heading}`}
                                        title={`Remove ${field.heading}`}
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
                        + Add a field
                    </button>
                ))}
        </section>
    );
}
