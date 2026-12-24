import { useEffect, useRef, useState, type ReactNode } from 'react';

import {
    AddButton,
    Badge,
    Button,
    Card,
    ConfirmModal,
    RadioCard,
    SectionRef,
    Select,
    TextArea,
    TextButton,
    ToolButton,
} from '../ui';
import type { Section } from '../ui';
import type { Block } from './AgreementEditor';
import { ClauseEditor, editableText, fromText, type PickableSection, type Span } from './ClauseEditor';
import { EditingHere } from './presence';
import { holdKeys } from './keyBuffer';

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

    // (ai) A "Section 5" typed as words is the standard's Section 5 (its sections never move), so it's shown and
    // followed as a reference too (ED-19); a number the standard doesn't have stays words.
    const typed = (text: string, key: number) => {
        if (!link) return <span key={key}>{text}</span>;
        const parts: ReactNode[] = [];
        let rest = 0;
        for (const found of text.matchAll(/\b(?:sections?|clauses?)\s+(\d+(?:\.\d+)*(?:\([a-z0-9]{1,4}\))*)/gi)) {
            const target = sections.find(
                (section) => section.reference?.toLowerCase() === `section ${found[1].toLowerCase()}`,
            );
            if (!target) continue;
            if (found.index > rest) parts.push(text.slice(rest, found.index));
            parts.push(
                link === 'jump' ? (
                    <SectionRef key={`${key}-${found.index}`} target={target.id} label={found[0]} />
                ) : (
                    <SectionRef key={`${key}-${found.index}`} target={target.id} label={found[0]} onGo={link} />
                ),
            );
            rest = found.index + found[0].length;
        }
        if (rest < text.length) parts.push(text.slice(rest));
        return <span key={key}>{parts}</span>;
    };

    return (
        <>
            {content.map((span, index) => {
                if (span.type === 'text') return typed(span.text, index);
                if (link === 'jump')
                    return <SectionRef key={index} target={span.target} label={reference(span.target)} />;
                if (link)
                    return <SectionRef key={index} target={span.target} label={reference(span.target)} onGo={link} />;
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
    /** (ai) Ids of the Changes in the newest published version: removing one leaves "Change N. [Deleted]". */
    published?: string[];
    onChange: (changes: Block[], summary: string) => void;
    onShow: (sectionId: string, from: string) => void;
}

/**
 * (ai) Part 3 of an agreement on standard terms: what this deal does differently. Each Change names one section of
 * the standard (by block id, so it survives renumbering) and replaces it, adds to it or removes it. Changes win
 * over the Cover Page and the standard terms. Click a Change's text to edit it in place; `{{` or `@` references a
 * section, and click away saves.
 */
export function Changes({ changes, sections, locked = false, published = [], onChange, onShow }: Props) {
    // (ai) A new Change being written when the page last closed comes back open (ED-17).
    const [adding, setAdding] = useState(() => storedDraft() !== null);
    // (ai) Removing a Change deletes the whole clause; it asks first, like a Cover Page field (lawyer round 4, item 9).
    const [removing, setRemoving] = useState<{ id: string; label: string; section: string } | null>(null);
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
                <p className="text-sm text-ink-2">
                    No changes: this agreement uses the standard terms exactly as published.
                </p>
            )}
            {changes.map((change, index) => {
                const target = change.amends ? byId.get(change.amends.target) : undefined;
                const effect = change.amends?.effect ?? 'replaces';
                const label = `Change ${index + 1}`;
                const from = `change-${change.id}`;
                // (ai) A published Change since removed keeps its number, so the ones after it keep theirs (JJ).
                if (!change.amends) {
                    return (
                        <div key={change.id} id={from} className="rounded-lg">
                            <Card>
                                <p className="text-sm">
                                    <span className="font-semibold tabular-nums">{label}.</span>{' '}
                                    <span className="text-ink-3">[Deleted]</span>
                                </p>
                            </Card>
                        </div>
                    );
                }
                return (
                    <div key={change.id} id={from} className="rounded-lg">
                        <Card>
                            <div className="flex flex-wrap items-center gap-2 text-sm">
                                <span className="font-semibold tabular-nums">{label}</span>
                                {locked ? (
                                    <Badge tone="info">{effectWords(effect)}</Badge>
                                ) : (
                                    <Select
                                        label={`${label}: what it does`}
                                        labelHidden
                                        compact
                                        value={effect}
                                        onChange={(event) => {
                                            const next = event.target.value as Effect;
                                            update(
                                                change.id,
                                                { amends: { target: change.amends!.target, effect: next } },
                                                `${label} now ${effectWords(next)} ${sectionName(target)}`,
                                            );
                                        }}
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
                                    </Select>
                                )}
                                <TextButton
                                    onClick={() => change.amends && onShow(change.amends.target, from)}
                                    className="font-medium text-accent"
                                >
                                    Section {sectionName(target)}
                                </TextButton>
                                {!locked && (
                                    <ToolButton
                                        tone="danger"
                                        aria-label={`Remove ${label}`}
                                        title={`Remove ${label} (asks first)`}
                                        onClick={() =>
                                            setRemoving({
                                                id: change.id,
                                                label,
                                                section: sectionName(target),
                                            })
                                        }
                                        className="ml-auto"
                                    >
                                        ✕
                                    </ToolButton>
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
                                    id={change.id}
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
                            // (ai) Focus lands on the new Change, not the page body (A11Y-2).
                            window.requestAnimationFrame(() =>
                                document.getElementById(`edit-change-${block.id}`)?.focus(),
                            );
                        }}
                    />
                ) : (
                    <AddButton onClick={() => setAdding(true)}>Add change</AddButton>
                ))}
            <ConfirmModal
                open={removing !== null}
                title={`Remove ${removing?.label ?? 'this Change'}?`}
                confirm={`Remove ${removing?.label ?? 'Change'}`}
                danger
                onCancel={() => setRemoving(null)}
                onConfirm={() => {
                    if (removing) {
                        // (ai) A published Change stays as "Change N. [Deleted]"; the server keeps it that way too.
                        onChange(
                            published.includes(removing.id)
                                ? changes.map((each) =>
                                      each.id === removing.id ? { ...each, content: [], amends: null } : each,
                                  )
                                : changes.filter((each) => each.id !== removing.id),
                            `Removed ${removing.label} (${removing.section})`,
                        );
                    }
                    setRemoving(null);
                }}
            >
                Its text is deleted from the draft, and Section {removing?.section} applies as published again.{' '}
                {removing && published.includes(removing.id)
                    ? `It was published, so it stays listed as "${removing.label}. [Deleted]" and later Changes keep their numbers.`
                    : 'Earlier versions keep it in the history.'}
            </ConfirmModal>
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
    id,
    label,
    optional,
    content,
    sections,
    numbered,
    onShow,
    onSave,
}: {
    id: string;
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
    // (ai) Leaving the editor puts focus back on this Change's Edit button rather than the page body, but only when
    // focus was lost with it: someone who clicked or tabbed into another field keeps their place (A11Y-28).
    const wasEditing = useRef(false);
    useEffect(() => {
        const lost = !document.activeElement || document.activeElement === document.body;
        if (wasEditing.current && !editing && lost) document.getElementById(`edit-change-${id}`)?.focus();
        wasEditing.current = editing;
    }, [editing, id]);

    if (editing) {
        return (
            <div className="relative mt-2 mb-8 rounded-md px-3 py-2 ring-1 ring-line">
                <EditingHere id={id} className="pointer-events-none absolute -top-2 right-2 z-10" />
                <ClauseEditor
                    blockId={id}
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
        // (ai) The text reads like a clause, so it's a box you click into; the references inside stay links of their
        // own. Keyboard and screen-reader users get a real "Edit" button beside it instead (A11Y-17).
        <div className="group relative mt-2 flex items-start gap-2 rounded-md px-3 py-2 leading-relaxed ring-1 ring-line-soft hover:ring-line-strong">
            <EditingHere id={id} className="pointer-events-none absolute -top-2 right-2 z-10" />
            <div
                className="min-w-0 flex-1 cursor-text"
                onClick={() => {
                    holdKeys();
                    setEditing(true);
                }}
            >
                {blank(content) ? (
                    <span className="text-ink-3">
                        {optional
                            ? 'Optional: why, or what applies instead'
                            : 'What this deal says instead, or in addition'}
                    </span>
                ) : (
                    <ChangeSpans content={content} sections={sections} link={onShow} />
                )}
                <span className="ml-2 text-xs text-ink-3 opacity-0 group-hover:opacity-100">
                    Click to edit · Type @ to link a section
                </span>
            </div>
            {/* (ai) The only way to the change's text by keyboard, so it reads as an action, not a hint. */}
            <TextButton
                id={`edit-change-${id}`}
                onClick={() => {
                    holdKeys();
                    setEditing(true);
                }}
                aria-label={`Edit the text of ${label}`}
                className="text-sm font-medium"
            >
                Edit
            </TextButton>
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
    // (ai) Kept in this browser as it's written, so a reload or a closed tab doesn't lose it; it becomes a real Change
    // (saved like every other edit) on ⌘Enter, "Add change", or clicking away once it's complete (ED-17).
    const stored = storedDraft();
    const [target, setTarget] = useState(stored?.target ?? '');
    const [effect, setEffect] = useState<Effect>(stored?.effect ?? 'replaces');
    const [text, setText] = useState(stored?.text ?? '');
    const section = numbered.find((each) => each.id === target);
    const ready = target !== '' && (effect === 'removes' || text.trim() !== '');
    const added = useRef(false);
    useEffect(() => {
        // (ai) Once added, the copy is gone for good: it must never seed the next new Change.
        if (added.current) return;
        storeDraft(target || text ? { target, effect, text } : null);
    }, [target, effect, text]);
    // (ai) The latest values, so an add triggered from a timer uses what's in the boxes now, not when it was scheduled.
    const latest = useRef({ target, effect, text, section });
    latest.current = { target, effect, text, section };
    const form = useRef<HTMLFormElement>(null);
    // (ai) When someone last pressed inside the form: Safari doesn't focus a radio whose label is clicked, so a blur
    // just after a press inside isn't clicking away.
    const pressedInside = useRef(0);
    // (ai) Leaving the page also blurs the form: that must keep it for next time, not add it half-saved.
    const leaving = useRef(false);
    useEffect(() => {
        const away = () => (leaving.current = true);
        window.addEventListener('beforeunload', away);
        window.addEventListener('pagehide', away);
        return () => {
            window.removeEventListener('beforeunload', away);
            window.removeEventListener('pagehide', away);
        };
    }, []);
    const add = () => {
        const now = latest.current;
        const complete = now.target !== '' && (now.effect === 'removes' || now.text.trim() !== '');
        if (!complete || added.current || leaving.current) return;
        added.current = true;
        storeDraft(null);
        onAdd(
            {
                id: `change-${crypto.randomUUID().slice(0, 8)}`,
                kind: 'change',
                content: now.effect === 'removes' ? [] : tidy(fromText(now.text.trim(), pickable(numbered))),
                children: [],
                amends: { target: now.target, effect: now.effect },
            },
            `Added a change: ${effectWords(now.effect)} ${sectionName(now.section)}`,
        );
    };

    return (
        <Card title="New change" level={3}>
            <form
                ref={form}
                onPointerDown={() => (pressedInside.current = Date.now())}
                className="space-y-3"
                onSubmit={(event) => {
                    event.preventDefault();
                    add();
                }}
                onKeyDown={(event) => {
                    if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
                        event.preventDefault();
                        add();
                    }
                }}
                onBlur={(event) => {
                    // (ai) Clicking away keeps it, as it does for a clause: complete, it's added; not yet, it waits.
                    // Clicking a label inside (a choice card) blurs with nowhere focused for a moment, so this checks
                    // where focus has landed a beat later rather than trusting the blur (ED-17 retest).
                    if (event.currentTarget.contains(event.relatedTarget as Node | null)) return;
                    window.setTimeout(() => {
                        if (!document.hasFocus()) return;
                        if (form.current?.contains(document.activeElement)) return;
                        if (Date.now() - pressedInside.current < 400) return;
                        add();
                    }, 150);
                }}
            >
                <Select
                    label="Which section of the Standard Terms?"
                    autoFocus
                    value={target}
                    onChange={(event) => {
                        // (ai) A Change that replaces a section starts from its words, so a small change stays
                        // small (lawyer round 4, item 5); text already typed or taken from another section is kept.
                        const next = numbered.find((each) => each.id === event.target.value);
                        const fromSection = text === '' || (section !== undefined && text === editableText(section));
                        setTarget(event.target.value);
                        if (effect === 'replaces' && fromSection) setText(next ? editableText(next) : '');
                    }}
                >
                    <option value="">Choose a section…</option>
                    {numbered.map((each) => (
                        <option key={each.id} value={each.id}>
                            {' '.repeat((each.depth - 1) * 3)}
                            {sectionName(each)}
                        </option>
                    ))}
                </Select>
                <fieldset className="text-sm">
                    <legend className="font-medium text-ink-2">What does this deal do with it?</legend>
                    <div className="mt-1 grid gap-2 sm:grid-cols-3">
                        {EFFECTS.map((each) => (
                            <RadioCard
                                key={each.value}
                                name="effect"
                                value={each.value}
                                checked={effect === each.value}
                                onChange={() => {
                                    setEffect(each.value);
                                    if (each.value === 'replaces' && text.trim() === '' && section) {
                                        setText(editableText(section));
                                    }
                                    if (each.value !== 'replaces' && section && text === editableText(section)) {
                                        setText('');
                                    }
                                }}
                                title={each.label}
                                hint={each.hint}
                            />
                        ))}
                    </div>
                </fieldset>
                {effect !== 'removes' && (
                    <TextArea
                        label={effect === 'replaces' ? 'What it says instead' : 'What it adds'}
                        value={text}
                        onChange={(event) => setText(event.target.value)}
                        hint={
                            <>
                                To refer to another section, write its number in double braces, like {'{{4.3}}'}. Once
                                added, click the text to edit it, and type @ to pick a section from a list.
                            </>
                        }
                    />
                )}
                <div className="flex flex-wrap items-center justify-end gap-2">
                    <p className="mr-auto text-xs text-ink-3">
                        {ready
                            ? 'Not added yet: ⌘Enter or clicking away adds it. Kept in this browser until then.'
                            : 'Not added yet: choose a section and write the text. Kept in this browser until then.'}
                    </p>
                    <Button
                        variant="secondary"
                        type="button"
                        onClick={() => {
                            added.current = true;
                            storeDraft(null);
                            onCancel();
                        }}
                    >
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

type NewChangeDraft = { target: string; effect: Effect; text: string };

/** (ai) Where a new Change being written is kept in this browser: one per agreement page. */
function draftKey() {
    return `new-change:${window.location.pathname}`;
}

function storedDraft(): NewChangeDraft | null {
    try {
        return JSON.parse(window.localStorage.getItem(draftKey()) ?? 'null');
    } catch {
        return null;
    }
}

function storeDraft(draft: NewChangeDraft | null) {
    try {
        if (draft) window.localStorage.setItem(draftKey(), JSON.stringify(draft));
        else window.localStorage.removeItem(draftKey());
    } catch {
        // (ai) Storage refused: the form still works; it just won't survive a reload.
    }
}
