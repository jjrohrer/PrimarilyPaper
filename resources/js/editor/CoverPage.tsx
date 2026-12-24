import { useState } from 'react';

import type { Block } from './AgreementEditor';
import { AddButton, Button, ConfirmModal, TextArea, TextField, ToolButton } from '../ui';
import { EditingHere } from './presence';
import { useKeeper } from './workingCopy';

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
        /^party \d|^provider$|^customer$|^partner$|^company$|^employee$/i,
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
    // (ai) The Order Form values the service agreements leave to the Cover Page (lawyer round 4, item 4).
    [/^cloud service$/i, 'What the customer gets access to, e.g. “Acme Analytics Platform, Enterprise tier”.'],
    [/^fees$/i, 'What the customer pays, e.g. “$24,000 per year, billed annually in advance”.'],
    [/^payment process$/i, 'How payment works, e.g. “Invoice; payment due 30 days from invoice date”.'],
    [/^payment period$/i, 'How long the customer has to pay an invoice, e.g. “30 days from the invoice date”.'],
    [/^deliverables$/i, 'What the provider hands over, e.g. “A migration plan and the migrated data set”.'],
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
    // (ai) A value being typed is kept as it changes, in case the page closes before it's committed on leaving the field.
    const keeper = useKeeper();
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

    // (ai) The ✕ looked like "clear this box"; removing a field the terms refer to deserves a second thought, asked in
    // the app's own dialog.
    const [removing, setRemoving] = useState<Block | null>(null);
    const remove = (field: Block) => setRemoving(field);

    return (
        <section
            aria-labelledby={bare ? undefined : 'cover-page'}
            className="mb-6 rounded-lg border border-line-soft bg-surface p-5"
        >
            {!bare && (
                <div className="mb-3 flex items-baseline justify-between gap-3">
                    <h2 id="cover-page" className="font-semibold">
                        Cover Page
                    </h2>
                    {fields.length > 0 && (
                        <p className={`text-xs ${filled < fields.length ? 'text-warning-ink' : 'text-ink-3'}`}>
                            {filled} of {fields.length} filled in
                        </p>
                    )}
                </div>
            )}
            {!locked && !bare && (
                <p className="mb-4 text-sm text-ink-2">
                    The terms below refer to these by name (&ldquo;the Governing Law&rdquo;, &ldquo;the Effective
                    Date&rdquo;). Each change is saved as a draft, like any edit.
                </p>
            )}
            <dl className="space-y-3">
                {fields.map((field) => (
                    <div key={field.id} className="grid gap-1 sm:grid-cols-[12rem_minmax(0,1fr)] sm:gap-4">
                        <dt className="pt-2 text-sm font-medium text-ink-2">
                            {field.heading} <EditingHere id={field.id} />
                        </dt>
                        <dd className="flex items-start gap-2">
                            {locked ? (
                                <p className="pt-2 text-sm">
                                    {fieldValue(field) || <span className="text-warning-ink">Not filled in</span>}
                                </p>
                            ) : (
                                <>
                                    <div className="min-w-0 flex-1">
                                        <TextArea
                                            id={`field-${field.id}`}
                                            label={field.heading ?? 'Field'}
                                            labelHidden
                                            autoGrow
                                            rows={1}
                                            defaultValue={fieldValue(field)}
                                            placeholder="Not filled in yet"
                                            hint={hint(field.heading)}
                                            onChange={(event) =>
                                                keeper.report(field.id, {
                                                    content: [{ type: 'text', text: event.target.value.trim() }],
                                                    has_heading: false,
                                                    heading: null,
                                                })
                                            }
                                            onFocus={() => keeper.open(field.id)}
                                            onBlur={(event) => {
                                                set(field.id, event.target.value.trim());
                                                keeper.open(null);
                                            }}
                                        />
                                        {/date/i.test(field.heading ?? '') && (
                                            <TextField
                                                label={`${field.heading}: pick a date`}
                                                name={`date-${field.id}`}
                                                type="date"
                                                className="mt-2 w-48"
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
                                        )}
                                    </div>
                                    <ToolButton
                                        tone="danger"
                                        aria-label={`Remove the ${field.heading} field`}
                                        title={`Remove the ${field.heading} field (asks first)`}
                                        onClick={() => remove(field)}
                                        className="pt-2"
                                    >
                                        ✕
                                    </ToolButton>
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
                        <TextField
                            label="Field name"
                            labelHidden
                            name="name"
                            autoFocus
                            placeholder="Name, e.g. Governing Law"
                            className="w-64"
                        />
                        <Button type="submit">Add</Button>
                        <Button variant="quiet" onClick={() => setAdding(false)}>
                            Cancel
                        </Button>
                    </form>
                ) : (
                    <AddButton onClick={() => setAdding(true)} className="mt-4">
                        Add field
                    </AddButton>
                ))}
            <ConfirmModal
                open={removing !== null}
                title={`Remove the “${removing?.heading ?? ''}” field?`}
                confirm="Remove field"
                danger
                onCancel={() => setRemoving(null)}
                onConfirm={() => {
                    if (removing) {
                        onChange(
                            fields.filter((each) => each.id !== removing.id),
                            `Cover Page: removed ${removing.heading}`,
                        );
                    }
                    setRemoving(null);
                }}
            >
                The terms refer to it by name. To empty it instead, delete its text.
            </ConfirmModal>
        </section>
    );
}
