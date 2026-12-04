import { useState } from 'react';

import { Badge, Button, Card, SectionRef } from '../ui';
import type { Section } from '../ui';
import type { Block } from './AgreementEditor';
import { ClauseEditor, fromText, type PickableSection, type Span } from './ClauseEditor';

export type Effect = 'replaces' | 'adds_to' | 'removes';

const EFFECTS: { value: Effect; label: string; hint: string }[] = [
    { value: 'replaces', label: 'Replaces', hint: 'This deal says something else instead.' },
    { value: 'adds_to', label: 'Adds to', hint: 'The section stands, plus this.' },
    { value: 'removes', label: 'Removes', hint: 'The section does not apply to this deal.' },
];

export const effectWords = (effect: Effect) => EFFECTS.find((each) => each.value === effect)!.label.toLowerCase();

/** (ai) A section of the standard terms as a Change can point at it: "4.3 Payment". */
export function sectionName(section: Section | undefined): string {
    if (!section) return 'a section that no longer exists';
    const number = section.reference?.replace(/^Section /, '') ?? '';
    return `${number} ${section.heading ?? section.text.slice(0, 60)}`.trim();
}

const REF =
    'font-semibold whitespace-nowrap text-indigo-700 underline decoration-indigo-300 underline-offset-2 hover:text-indigo-900 hover:decoration-indigo-600';

/**
 * (ai) A Change's text with its section references by today's numbers. `link` says what a reference does: open the
 * terms at that section (a function), jump to it on the same page ('jump'), or nothing, as on paper.
 */
export function ChangeSpans({
    content,
    sections,
    link,
}: {
    content: Span[];
    sections: Section[];
    link?: 'jump' | ((target: string) => void);
}) {
    const reference = (target: string) =>
        sections.find((section) => section.id === target)?.reference ?? 'a section that no longer exists';

    return (
        <>
            {content.map((span, index) => {
                if (span.type === 'text') return <span key={index}>{span.text}</span>;
                if (link === 'jump')
                    return <SectionRef key={index} target={span.target} label={reference(span.target)} />;
                if (link)
                    return (
                        <button
                            key={index}
                            type="button"
                            onClick={(event) => {
                                event.stopPropagation();
                                link(span.target);
                            }}
                            className={REF}
                        >
                            {reference(span.target)}
                        </button>
                    );
                return <span key={index}>{reference(span.target)}</span>;
            })}
        </>
    );
}

const blank = (content: Span[]) => content.every((span) => span.type === 'text' && !span.text.trim());

/** (ai) Trims the outer spaces and joins neighbouring text, so a save with nothing new compares equal. */
function tidy(content: Span[]): Span[] {
    const joined: Span[] = [];
    for (const span of content) {
        const last = joined[joined.length - 1];
        if (span.type === 'text' && last?.type === 'text')
            joined[joined.length - 1] = { ...last, text: last.text + span.text };
        else joined.push(span);
    }
    const first = joined[0];
    if (first?.type === 'text') joined[0] = { ...first, text: first.text.trimStart() };
    const end = joined[joined.length - 1];
    if (end?.type === 'text') joined[joined.length - 1] = { ...end, text: end.text.trimEnd() };
    return joined.filter((span) => span.type !== 'text' || span.text !== '');
}

interface Props {
    changes: Block[];
    /** (ai) The standard terms' numbered sections, which Changes can point at. */
    sections: Section[];
    locked?: boolean;
    onChange: (changes: Block[], summary: string) => void;
    onShow: (sectionId: string, from: string) => void;
}

/**
 * (ai) Part 3 of an agreement on standard terms: what this deal does differently. Each Change names one section of
 * the standard (by block id, so it survives renumbering) and replaces it, adds to it or removes it. Changes win
 * over the Cover Page and the standard terms. Click a Change's text to edit it in place; `{{` or `@` references a
 * section, and click away saves.
 */
export function Changes({ changes, sections, locked = false, onChange, onShow }: Props) {
    const [adding, setAdding] = useState(false);
    const byId = new Map(sections.map((section) => [section.id, section]));
    const numbered = sections.filter((section) => section.kind === 'clause' && section.reference);

    const update = (id: string, patch: Partial<Block>, summary: string) =>
        onChange(
            changes.map((change) => (change.id === id ? { ...change, ...patch } : change)),
            summary,
        );

    return (
        <div className="space-y-3">
            {changes.length === 0 && !adding && (
                <p className="text-sm text-stone-600">
                    No changes: this agreement uses the standard terms exactly as published.
                </p>
            )}
            {changes.map((change, index) => {
                const target = change.amends ? byId.get(change.amends.target) : undefined;
                const effect = change.amends?.effect ?? 'replaces';
                const label = `Change ${index + 1}`;
                const from = `change-${change.id}`;
                return (
                    <div key={change.id} id={from} className="rounded-lg">
                        <Card>
                            <div className="flex flex-wrap items-center gap-2 text-sm">
                                <span className="font-semibold tabular-nums">{label}</span>
                                {locked ? (
                                    <Badge tone="info">{effectWords(effect)}</Badge>
                                ) : (
                                    <select
                                        aria-label={`${label}: what it does`}
                                        value={effect}
                                        onChange={(event) => {
                                            const next = event.target.value as Effect;
                                            update(
                                                change.id,
                                                { amends: { target: change.amends!.target, effect: next } },
                                                `${label} now ${effectWords(next)} ${sectionName(target)}`,
                                            );
                                        }}
                                        className="rounded-md border border-stone-300 bg-white px-2 py-1 text-sm"
                                    >
                                        {EFFECTS.map((each) => {
                                            // (ai) Replacing or adding needs words, so write them before switching.
                                            const wordless = each.value !== 'removes' && blank(change.content);
                                            return (
                                                <option key={each.value} value={each.value} disabled={wordless}>
                                                    {each.label}
                                                    {wordless ? ' (write the text first)' : ''}
                                                </option>
                                            );
                                        })}
                                    </select>
                                )}
                                <button
                                    type="button"
                                    onClick={() => change.amends && onShow(change.amends.target, from)}
                                    className="font-medium text-indigo-700 underline hover:text-indigo-900"
                                >
                                    Section {sectionName(target)}
                                </button>
                                {!locked && (
                                    <button
                                        type="button"
                                        aria-label={`Remove ${label}`}
                                        title={`Remove ${label}`}
                                        onClick={() =>
                                            onChange(
                                                changes.filter((each) => each.id !== change.id),
                                                `Removed ${label} (${sectionName(target)})`,
                                            )
                                        }
                                        className="ml-auto px-1 text-stone-400 hover:text-red-700"
                                    >
                                        ✕
                                    </button>
                                )}
                            </div>
                            {locked ? (
                                !blank(change.content) && (
                                    <p className="mt-2 leading-relaxed">
                                        <ChangeSpans
                                            content={change.content}
                                            sections={sections}
                                            link={(at) => onShow(at, from)}
                                        />
                                    </p>
                                )
                            ) : (
                                <ChangeText
                                    key={change.id}
                                    label={label}
                                    optional={effect === 'removes'}
                                    content={change.content}
                                    sections={sections}
                                    numbered={numbered}
                                    onShow={(at) => onShow(at, from)}
                                    onSave={(content) =>
                                        update(change.id, { content }, `${label} (${sectionName(target)}) reworded`)
                                    }
                                />
                            )}
                        </Card>
                    </div>
                );
            })}

            {!locked &&
                (adding ? (
                    <NewChange
                        numbered={numbered}
                        onCancel={() => setAdding(false)}
                        onAdd={(block, summary) => {
                            setAdding(false);
                            onChange([...changes, block], summary);
                        }}
                    />
                ) : (
                    <button
                        type="button"
                        onClick={() => setAdding(true)}
                        className="w-full rounded-lg border border-dashed border-stone-300 px-4 py-3 text-sm text-stone-600 hover:border-stone-400 hover:bg-white hover:text-stone-900"
                    >
                        + Add a change: pick a section of the Standard Terms, then say what&apos;s different
                    </button>
                ))}
        </div>
    );
}

const pickable = (numbered: Section[]): PickableSection[] =>
    numbered.map((section) => ({
        id: section.id,
        reference: section.reference ?? section.id,
        summary: section.heading ?? section.text.slice(0, 80),
    }));

/**
 * (ai) A Change's words, read like the rest of the agreement until clicked; then edited in place with the clause
 * editor, so `{{` or `@` picks a section to refer to. Click away or Enter saves; Esc cancels. A Change that
 * replaces or adds can't be emptied (the server refuses it), so clearing its text keeps the old words.
 */
function ChangeText({
    label,
    optional,
    content,
    sections,
    numbered,
    onShow,
    onSave,
}: {
    label: string;
    /** (ai) A Change that removes a section may say why, or nothing. */
    optional: boolean;
    content: Span[];
    sections: Section[];
    numbered: Section[];
    onShow: (target: string) => void;
    onSave: (content: Span[]) => void;
}) {
    const [editing, setEditing] = useState(false);

    if (editing) {
        return (
            <div className="mt-2 mb-8 rounded-md px-3 py-2 ring-1 ring-stone-300">
                <ClauseEditor
                    spans={content}
                    label={(id) => sections.find((section) => section.id === id)?.reference ?? 'missing section'}
                    sections={pickable(numbered)}
                    terms={[]}
                    onSave={(spans) => {
                        setEditing(false);
                        const next = tidy(spans);
                        if ((blank(next) && !optional) || JSON.stringify(next) === JSON.stringify(tidy(content)))
                            return;
                        onSave(next);
                    }}
                    onCancel={() => setEditing(false)}
                    onRestructure={() => undefined}
                />
            </div>
        );
    }

    return (
        // (ai) The text reads like a clause, so it's a box you click into rather than a button; the references
        // inside it stay links of their own.
        <div
            tabIndex={0}
            aria-label={`${label}: text. Press Enter to edit.`}
            onClick={() => setEditing(true)}
            onKeyDown={(event) => {
                if (event.key !== 'Enter' || event.target !== event.currentTarget) return;
                event.preventDefault();
                setEditing(true);
            }}
            className="group mt-2 cursor-text rounded-md px-3 py-2 leading-relaxed ring-1 ring-stone-200 hover:ring-stone-300 focus:ring-2 focus:ring-stone-300 focus:outline-none"
        >
            {blank(content) ? (
                <span className="text-stone-400">
                    {optional
                        ? 'Optional: why, or what applies instead'
                        : 'What this deal says instead, or in addition'}
                </span>
            ) : (
                <ChangeSpans content={content} sections={sections} link={onShow} />
            )}
            <span className="ml-2 text-xs text-stone-400 opacity-0 group-hover:opacity-100 group-focus:opacity-100">
                Click to edit · {'{{'} refers to a section
            </span>
        </div>
    );
}

function NewChange({
    numbered,
    onCancel,
    onAdd,
}: {
    numbered: Section[];
    onCancel: () => void;
    onAdd: (block: Block, summary: string) => void;
}) {
    const [target, setTarget] = useState('');
    const [effect, setEffect] = useState<Effect>('replaces');
    const [text, setText] = useState('');
    const section = numbered.find((each) => each.id === target);
    const ready = target !== '' && (effect === 'removes' || text.trim() !== '');

    return (
        <Card title="New change">
            <form
                className="space-y-3"
                onSubmit={(event) => {
                    event.preventDefault();
                    if (!ready) return;
                    onAdd(
                        {
                            id: `change-${crypto.randomUUID().slice(0, 8)}`,
                            kind: 'change',
                            content: effect === 'removes' ? [] : tidy(fromText(text.trim(), pickable(numbered))),
                            children: [],
                            amends: { target, effect },
                        },
                        `Added a change: ${effectWords(effect)} ${sectionName(section)}`,
                    );
                }}
            >
                <label className="block text-sm">
                    <span className="font-medium text-stone-700">Which section of the Standard Terms?</span>
                    <select
                        autoFocus
                        value={target}
                        onChange={(event) => setTarget(event.target.value)}
                        className="mt-1 block w-full rounded-md border border-stone-300 bg-white px-2 py-2"
                    >
                        <option value="">Choose a section…</option>
                        {numbered.map((each) => (
                            <option key={each.id} value={each.id}>
                                {' '.repeat((each.depth - 1) * 3)}
                                {sectionName(each)}
                            </option>
                        ))}
                    </select>
                </label>
                <fieldset className="text-sm">
                    <legend className="font-medium text-stone-700">What does this deal do with it?</legend>
                    <div className="mt-1 grid gap-2 sm:grid-cols-3">
                        {EFFECTS.map((each) => (
                            <label
                                key={each.value}
                                className={`rounded-md border px-3 py-2 ${effect === each.value ? 'border-indigo-400 bg-indigo-50' : 'border-stone-300'}`}
                            >
                                <input
                                    type="radio"
                                    name="effect"
                                    value={each.value}
                                    checked={effect === each.value}
                                    onChange={() => setEffect(each.value)}
                                    className="mr-2"
                                />
                                <span className="font-medium">{each.label}</span>
                                <span className="mt-0.5 block text-xs text-stone-500">{each.hint}</span>
                            </label>
                        ))}
                    </div>
                </fieldset>
                {effect !== 'removes' && (
                    <label className="block text-sm">
                        <span className="font-medium text-stone-700">
                            {effect === 'replaces' ? 'What it says instead' : 'What it adds'}
                        </span>
                        <textarea
                            value={text}
                            onChange={(event) => setText(event.target.value)}
                            className="mt-1 block min-h-20 w-full rounded-md border border-stone-300 px-3 py-2 text-base"
                        />
                        <span className="mt-1 block text-xs text-stone-500">
                            To refer to another section, write its number in double braces, like {'{{4.3}}'}. Once
                            added, click the text to edit it, and type {'{{'} to pick a section from a list.
                        </span>
                    </label>
                )}
                <div className="flex justify-end gap-2">
                    <Button variant="secondary" type="button" onClick={onCancel}>
                        Cancel
                    </Button>
                    <Button type="submit" disabled={!ready}>
                        Add change
                    </Button>
                </div>
            </form>
        </Card>
    );
}
