import { useState } from 'react';

import { Badge, Button, Card } from '../ui';
import type { Section } from '../ui';
import type { Block } from './AgreementEditor';

export type Effect = 'replaces' | 'adds_to' | 'removes';

const EFFECTS: { value: Effect; label: string; hint: string }[] = [
    { value: 'replaces', label: 'Replaces', hint: 'This deal says something else instead.' },
    { value: 'adds_to', label: 'Adds to', hint: 'The section stands, plus this.' },
    { value: 'removes', label: 'Removes', hint: 'The section does not apply to this deal.' },
];

export const effectWords = (effect: Effect) => EFFECTS.find((each) => each.value === effect)!.label.toLowerCase();

const plain = (block: Block) => block.content.map((span) => (span.type === 'text' ? span.text : '')).join('');

/** (ai) A section of the standard terms as a Change can point at it: "4.3 Payment". */
export function sectionName(section: Section | undefined): string {
    if (!section) return 'a section that no longer exists';
    const number = section.reference?.replace(/^Section /, '') ?? '';
    return `${number} ${section.heading ?? section.text.slice(0, 60)}`.trim();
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
 * over the Cover Page and the standard terms. Text saves when you leave the box.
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
                return (
                    <div key={change.id} id={`change-${change.id}`} className="rounded-lg">
                        <Card>
                            <div className="flex flex-wrap items-center gap-2 text-sm">
                                <span className="font-semibold tabular-nums">{label}</span>
                                {locked ? (
                                    <Badge tone="info">{effectWords(effect)}</Badge>
                                ) : (
                                    <select
                                        aria-label={`${label}: what it does`}
                                        value={effect}
                                        onChange={(event) =>
                                            update(
                                                change.id,
                                                {
                                                    amends: {
                                                        target: change.amends!.target,
                                                        effect: event.target.value as Effect,
                                                    },
                                                },
                                                `${label} now ${effectWords(event.target.value as Effect)} ${sectionName(target)}`,
                                            )
                                        }
                                        className="rounded-md border border-stone-300 bg-white px-2 py-1 text-sm"
                                    >
                                        {EFFECTS.map((each) => (
                                            <option key={each.value} value={each.value}>
                                                {each.label}
                                            </option>
                                        ))}
                                    </select>
                                )}
                                <button
                                    type="button"
                                    onClick={() => change.amends && onShow(change.amends.target, `change-${change.id}`)}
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
                            {locked
                                ? plain(change) && <p className="mt-2 leading-relaxed">{plain(change)}</p>
                                : effect !== 'removes' && (
                                      <textarea
                                          aria-label={`${label}: text`}
                                          defaultValue={plain(change)}
                                          placeholder="What this deal says instead, or in addition"
                                          onBlur={(event) => {
                                              const text = event.target.value.trim();
                                              if (text === plain(change)) return;
                                              update(
                                                  change.id,
                                                  { content: text ? [{ type: 'text', text }] : [] },
                                                  `${label} (${sectionName(target)}) reworded`,
                                              );
                                          }}
                                          className="mt-2 block min-h-16 w-full resize-y rounded-md border border-stone-300 px-3 py-2 text-base [field-sizing:content] focus:border-stone-500 focus:ring-2 focus:ring-stone-200 focus:outline-none"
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
                            content: effect === 'removes' || !text.trim() ? [] : [{ type: 'text', text: text.trim() }],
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
                                {' '.repeat((each.depth - 1) * 3)}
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
