import { useState, type ReactNode } from 'react';

import { Button, Card, ClauseText, flash, jumpTo, SegmentedControl, SlideOver } from '../ui';
import type { Section } from '../ui';
import type { Block } from './AgreementEditor';
import { Changes, ChangeSpans, effectWords, sectionName, type Effect } from './Changes';
import { CoverPage, fieldValue } from './CoverPage';

interface Props {
    standard: string;
    fields: Block[];
    changes: Block[];
    /** (ai) The saved version's numbered sections (the standard terms never change, so their numbers hold). */
    sections: Section[];
    printout: boolean;
    /** (ai) Ids of the Changes in the newest published version: removing one leaves "Change N. [Deleted]". */
    publishedChanges: string[];
    onFields: (fields: Block[], summary: string) => void;
    onChanges: (changes: Block[], summary: string) => void;
}

/**
 * (ai) An agreement on standard terms, in three numbered parts read in order of authority: the Cover Page (the
 * deal's values), the Standard Terms (used exactly as published: locked, read in a slide-over), and the Changes
 * (what this deal does differently; they win). The printout shows the same parts as one document.
 */
export function StandardAgreement({
    standard,
    fields,
    changes,
    sections,
    printout,
    publishedChanges,
    onFields,
    onChanges,
}: Props) {
    const [reading, setReading] = useState<{ from: string; at?: string } | null>(null);
    const [as, setAs] = useState<'amended' | 'published'>('amended');
    const terms = sections.filter(
        (section) => section.kind === 'clause' || section.kind === 'paragraph' || section.kind === 'table',
    );
    const filled = fields.filter((field) => fieldValue(field).trim()).length;

    const read = (from: string, at?: string) => {
        setReading({ from, at });
        if (at) window.setTimeout(() => jumpTo(at), 350);
    };
    const close = () => {
        const from = reading?.from;
        setReading(null);
        if (from) window.setTimeout(() => flash(from), 50);
    };

    if (printout) return <Printout standard={standard} fields={fields} changes={changes} terms={terms} />;

    return (
        <div className="space-y-8">
            <section id="part-cover" className="rounded-lg">
                <PartHeading
                    number={1}
                    title="Cover Page"
                    note="Deal details referenced by the Standard Terms."
                    status={
                        <span className={filled < fields.length ? 'text-warning-ink' : 'text-success-ink'}>
                            {filled} of {fields.length} filled in
                        </span>
                    }
                />
                <CoverPage fields={fields} onChange={onFields} bare />
            </section>

            <section id="part-terms" className="rounded-lg">
                <PartHeading
                    number={2}
                    title="Standard Terms"
                    note="Used exactly as published."
                    status={<span className="text-success-ink">✓ Unchanged</span>}
                />
                <Card>
                    <div className="flex flex-wrap items-start justify-between gap-4">
                        <div className="min-w-0">
                            <p className="font-semibold">{standard}</p>
                            <p className="mt-1 text-sm text-ink-2">
                                {terms.filter((section) => section.kind === 'clause').length} sections, as published
                            </p>
                            <p className="mt-3 flex items-center gap-2 text-sm text-ink-2">
                                <LockIcon />
                                Not editable. Record deviations under Changes.
                            </p>
                        </div>
                        <Button variant="secondary" onClick={() => read('part-terms')}>
                            Read the terms
                        </Button>
                    </div>
                </Card>
            </section>

            <section id="part-changes" className="rounded-lg">
                <PartHeading
                    number={3}
                    title="Changes"
                    note="Amendments to the Standard Terms. Each takes precedence over the section it references."
                    status={
                        <span className="text-ink-3">
                            {changes.length} {changes.length === 1 ? 'change' : 'changes'}
                        </span>
                    }
                />
                <Changes
                    changes={changes}
                    sections={sections}
                    published={publishedChanges}
                    onChange={onChanges}
                    onShow={(at, from) => read(from, at)}
                />
            </section>

            <SlideOver open={reading !== null} onClose={close} eyebrow="Standard Terms · read only" title={standard}>
                {changes.length > 0 && (
                    <div className="mb-3">
                        <SegmentedControl
                            label="Read the terms"
                            options={[
                                { value: 'amended', label: 'With our Changes' },
                                { value: 'published', label: 'As published' },
                            ]}
                            value={as}
                            onChange={setAs}
                        />
                    </div>
                )}
                <p className="mb-4 flex items-center gap-2 rounded-md bg-surface-muted px-3 py-2 text-sm text-ink-2">
                    <LockIcon />
                    {changes.length > 0 && as === 'amended'
                        ? 'A reading aid: the terms with each Change shown where it applies. The agreement itself is the Cover Page, the Changes and these terms unchanged.'
                        : 'Exactly as published. To change a section, close this and add a Change.'}
                </p>
                {changes.length > 0 && as === 'amended' ? (
                    <Amended terms={terms} changes={changes} sections={sections} />
                ) : (
                    <Terms terms={terms} changes={changes} sections={sections} />
                )}
            </SlideOver>
        </div>
    );
}

function Terms({ terms, changes, sections }: { terms: Section[]; changes: Block[]; sections: Section[] }) {
    return (
        <div className="space-y-3">
            {terms.map((section) => (
                <div key={section.id} style={{ marginLeft: `${Math.max(0, section.depth - 1) * 1.5}rem` }}>
                    <ClauseText section={section} />
                    {changes
                        .filter((change) => change.amends?.target === section.id)
                        .map((change) => (
                            <p
                                key={change.id}
                                className="mt-1 rounded-md bg-accent-soft px-3 py-1.5 text-sm text-accent-strong ring-1 ring-accent-line"
                            >
                                Changed by Change {changes.indexOf(change) + 1} (
                                {effectWords(change.amends!.effect as Effect)}{' '}
                                {sectionName(sections.find((each) => each.id === section.id))})
                                {change.content.length > 0 ? ': ' : '.'}
                                <ChangeSpans content={change.content} sections={sections} link="jump" />
                            </p>
                        ))}
                </div>
            ))}
        </div>
    );
}

/**
 * (ai) The standard terms read with the Changes in place: a replaced or removed section (and everything under it) is
 * struck through, with the Change's words after it; an addition follows the section it adds to. Nothing here is
 * saved: it is the same three parts, arranged for reading.
 */
function Amended({ terms, changes, sections }: { terms: Section[]; changes: Block[]; sections: Section[] }) {
    const parents = new Map(sections.map((section) => [section.id, section.parent_id]));
    const struck = (id: string) =>
        changes.some(
            (change) => change.amends?.target === id && ['replaces', 'removes'].includes(change.amends.effect),
        );
    const coveredByParent = (id: string) => {
        for (let up = parents.get(id); up; up = parents.get(up)) if (struck(up)) return true;
        return false;
    };

    return (
        <div className="space-y-3">
            {terms.map((section) => {
                const own = changes.filter((change) => change.amends?.target === section.id);
                const out = struck(section.id) || coveredByParent(section.id);
                return (
                    <div key={section.id} style={{ marginLeft: `${Math.max(0, section.depth - 1) * 1.5}rem` }}>
                        <div className={out ? 'text-ink-3 line-through [&_a]:text-ink-3' : ''}>
                            <ClauseText section={section} />
                        </div>
                        {own.map((change) => {
                            const effect = change.amends!.effect as Effect;
                            return (
                                <div
                                    key={change.id}
                                    className="mt-1 border-l-4 border-accent bg-accent-soft/60 py-1.5 pr-3 pl-3 leading-relaxed"
                                >
                                    <span className="text-xs font-semibold tracking-wide text-accent-strong uppercase">
                                        Change {changes.indexOf(change) + 1} · {effectWords(effect)}
                                        {/* (ai) A real separator, so a screen reader doesn't run the label into the
                                            text ("REPLACESThis", A11Y-31). */}
                                        <span className="sr-only">:</span>
                                    </span>{' '}
                                    {change.content.length > 0 ? (
                                        <ChangeSpans content={change.content} sections={sections} link="jump" />
                                    ) : (
                                        <span className="text-ink-2">This section does not apply.</span>
                                    )}
                                </div>
                            );
                        })}
                    </div>
                );
            })}
        </div>
    );
}

/** (ai) The whole agreement as one document, in the order a reader takes it. */
function Printout({
    standard,
    fields,
    changes,
    terms,
}: {
    standard: string;
    fields: Block[];
    changes: Block[];
    terms: Section[];
}) {
    return (
        <article className="space-y-8 rounded-lg border border-line-soft bg-surface p-8 leading-relaxed">
            <section>
                <h2 className="mb-3 text-lg font-semibold">Cover Page</h2>
                <dl className="grid gap-x-6 gap-y-2 sm:grid-cols-[14rem_minmax(0,1fr)]">
                    {fields.map((field) => (
                        <div key={field.id} className="contents">
                            <dt className="font-medium">{field.heading}</dt>
                            <dd>
                                {/* (ai) A "Section 5" typed here is the standard's Section 5, so it links (ED-19). */}
                                {fieldValue(field) ? (
                                    <ChangeSpans
                                        content={[{ type: 'text', text: fieldValue(field) }]}
                                        sections={terms}
                                        link="jump"
                                    />
                                ) : (
                                    <span className="text-warning-ink">not filled in</span>
                                )}
                            </dd>
                        </div>
                    ))}
                </dl>
            </section>
            {changes.length > 0 && (
                <section>
                    <h2 className="mb-1 text-lg font-semibold">Changes</h2>
                    <p className="mb-3 text-sm text-ink-2">
                        Where they conflict, these Changes control over the Cover Page and the Standard Terms.
                    </p>
                    <ol className="space-y-2">
                        {changes.map((change, index) => (
                            <li key={change.id}>
                                {change.amends ? (
                                    <>
                                        <span className="font-semibold">Change {index + 1}</span> (
                                        {effectWords(change.amends.effect as Effect)}{' '}
                                        {sectionName(terms.find((section) => section.id === change.amends!.target))}).{' '}
                                        <ChangeSpans content={change.content} sections={terms} link="jump" />
                                    </>
                                ) : (
                                    <>
                                        <span className="font-semibold">Change {index + 1}.</span>{' '}
                                        <span className="text-ink-3">[Deleted]</span>
                                    </>
                                )}
                            </li>
                        ))}
                    </ol>
                </section>
            )}
            <section>
                <h2 className="mb-3 text-lg font-semibold">Standard Terms: {standard}</h2>
                <div className="space-y-3">
                    {terms.map((section) => (
                        <div key={section.id} style={{ marginLeft: `${Math.max(0, section.depth - 1) * 1.5}rem` }}>
                            <ClauseText section={section} />
                        </div>
                    ))}
                </div>
            </section>
        </article>
    );
}

function PartHeading({
    number,
    title,
    note,
    status,
}: {
    number: number;
    title: string;
    note: string;
    status: ReactNode;
}) {
    return (
        <div className="mb-3 flex flex-wrap items-end justify-between gap-2">
            <div>
                <h2 className="flex items-center gap-2 text-lg font-semibold">
                    <span className="inline-flex size-7 items-center justify-center rounded-full bg-action text-sm text-on-action">
                        {number}
                    </span>
                    {title}
                </h2>
                <p className="mt-1 text-sm text-ink-2">{note}</p>
            </div>
            <p className="text-sm font-medium">{status}</p>
        </div>
    );
}

function LockIcon() {
    return (
        <svg
            aria-hidden
            viewBox="0 0 20 20"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.6"
            className="size-4 shrink-0"
        >
            <rect x="4" y="9" width="12" height="8" rx="1.5" />
            <path d="M7 9V6.5a3 3 0 0 1 6 0V9" />
        </svg>
    );
}
