import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';

import { Badge, Button, Card, DefinedTerm, jumpTo, Page, SectionRef } from '../../../ui';

/**
 * (ai) A clickable mockup of the block editor. Nothing is saved. It exists to try the interaction design:
 * the block handle and its menu (every action carries the sub-clauses), `@` / `{{` references kept by block id,
 * defined terms that open their definition, and the printout view where all of that becomes plain words.
 * Numbering is recomputed here only for the mockup; the real editor will take numbers from the server compiler.
 */

type Span = { type: 'text'; text: string } | { type: 'ref'; target: string };

interface Block {
    id: string;
    kind: 'title' | 'clause' | 'paragraph';
    heading?: string | null;
    content: Span[];
    children: Block[];
}

interface Numbered {
    label: string | null;
    reference: string | null;
    depth: number;
}

type View = 'editor' | 'printout';

export default function EditorMockup({ blocks: initial }: { blocks: Block[] }) {
    const [blocks, setBlocks] = useState<Block[]>(initial);
    const [view, setView] = useState<View>('editor');
    const [editing, setEditing] = useState<string | null>(null);
    const [note, setNote] = useState<string | null>(null);

    const numbers = useMemo(() => numberAll(blocks), [blocks]);
    const terms = useMemo(() => definedTerms(blocks), [blocks]);

    // (ai) FLIP: remember where every section sat before a change, then glide each one from there to its new place.
    // (ai) After a move, the moved section pulses where it landed and stays softly highlighted (jumpTo).
    const before = useRef<Map<string, DOMRect>>(new Map());
    const landed = useRef<string | null>(null);
    const act = (next: Block[] | null, message: string, moved?: string) => {
        if (next) {
            before.current = rowRects();
            landed.current = moved ?? null;
            setBlocks(next);
        }
        setNote(next ? message : 'That move is not possible here.');
    };
    useLayoutEffect(() => {
        const old = before.current;
        before.current = new Map();
        const moved = landed.current;
        landed.current = null;
        if (moved) window.setTimeout(() => jumpTo(moved, { scroll: false }), 260);
        if (old.size === 0 || window.matchMedia?.('(prefers-reduced-motion: reduce)').matches) return;
        for (const [id, rect] of rowRects()) {
            const was = old.get(id);
            const row = document.getElementById(`block-${id}`);
            if (!row) continue;
            if (!was) {
                row.animate?.([{ opacity: 0 }, { opacity: 1 }], { duration: 250 });
                continue;
            }
            const dx = was.left - rect.left;
            const dy = was.top - rect.top;
            if (dx === 0 && dy === 0) continue;
            row.animate?.([{ transform: `translate(${dx}px, ${dy}px)` }, { transform: 'translate(0, 0)' }], {
                duration: 280,
                easing: 'cubic-bezier(0.2, 0, 0, 1)',
            });
        }
    }, [blocks]);

    const [dragging, setDragging] = useState<string | null>(null);
    const [over, setOver] = useState<DropTarget | null>(null);
    const drop = (target: DropTarget) => {
        const id = dragging;
        setDragging(null);
        setOver(null);
        if (!id || id === target.id) return;
        const moved = moveTo(blocks, id, target);
        const name = numbers[id]?.reference ?? 'the section';
        const place = { before: 'before', after: 'after', inside: 'into' }[target.where];
        act(moved, `Moved ${name} ${place} ${numbers[target.id]?.reference ?? 'the section'} (drag).`, id);
    };

    return (
        <Page
            eyebrow="Admin · Design language · Mockup"
            title="Block editor"
            aside={
                <div className="flex gap-2">
                    <Button variant={view === 'editor' ? 'primary' : 'secondary'} onClick={() => setView('editor')}>
                        Editor
                    </Button>
                    <Button variant={view === 'printout' ? 'primary' : 'secondary'} onClick={() => setView('printout')}>
                        Printout
                    </Button>
                </div>
            }
        >
            <p className="mb-4 rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-900 ring-1 ring-amber-300">
                Mockup: nothing is saved. Hover a clause for its handle (⋮⋮). Click text to edit it; type{' '}
                <code className="font-mono">@</code> or <code className="font-mono">{'{{'}</code> to reference another
                section. Drag ⋮⋮ to move a section (its menu lists the keyboard shortcuts). Click a defined term to see
                its definition; click a section number to jump to it.
            </p>
            {note && <p className="mb-4 text-sm text-stone-600">{note}</p>}

            {view === 'editor' ? (
                <Card>
                    <BlockList
                        blocks={blocks}
                        all={blocks}
                        numbers={numbers}
                        terms={terms}
                        editing={editing}
                        setEditing={setEditing}
                        onChange={act}
                        setNote={setNote}
                        drag={{ dragging, setDragging, over, setOver, drop }}
                    />
                </Card>
            ) : (
                <Printout blocks={blocks} numbers={numbers} />
            )}

            <div className="mt-6 flex flex-wrap items-center gap-3 text-sm text-stone-600">
                <Badge>{Object.keys(terms).length} defined terms</Badge>
                <Button
                    variant="secondary"
                    disabled={editing !== null}
                    onClick={() => act(initial, 'Back to the sample agreement.')}
                >
                    Reset mockup
                </Button>
            </div>
        </Page>
    );
}

interface ListProps {
    blocks: Block[];
    all: Block[];
    numbers: Record<string, Numbered>;
    terms: Record<string, Block>;
    editing: string | null;
    setEditing: (id: string | null) => void;
    onChange: (next: Block[] | null, message: string, moved?: string) => void;
    setNote: (note: string) => void;
    drag: {
        dragging: string | null;
        setDragging: (id: string | null) => void;
        over: DropTarget | null;
        setOver: (target: DropTarget | null) => void;
        drop: (target: DropTarget) => void;
    };
}

function BlockList(props: ListProps) {
    return (
        <ol className="space-y-1">
            {props.blocks.map((block) => (
                <BlockRow key={block.id} block={block} {...props} />
            ))}
        </ol>
    );
}

function BlockRow({ block, ...props }: ListProps & { block: Block }) {
    const { all, numbers, terms, editing, setEditing, onChange, setNote, drag } = props;
    const [menu, setMenu] = useState(false);
    // (ai) While any section is being edited, nothing else can be moved or opened: the edit box shows references by
    // number, and a move elsewhere would renumber them underneath it.
    const locked = editing !== null;
    useEffect(() => {
        if (locked) setMenu(false);
    }, [locked]);
    const number = numbers[block.id];
    const descendants = countDescendants(block);
    const carrying = descendants > 0 ? ` with its ${descendants} sub-clause${descendants === 1 ? '' : 's'}` : '';
    const name = number?.reference ?? 'this block';

    const actions: [string, () => void, string?][] = [
        ['Move up', () => onChange(shift(all, block.id, -1), `Moved ${name}${carrying} up.`, block.id), '⌘⇧↑'],
        ['Move down', () => onChange(shift(all, block.id, 1), `Moved ${name}${carrying} down.`, block.id), '⌘⇧↓'],
        ['Indent', () => onChange(indent(all, block.id), `Indented ${name}${carrying}.`, block.id), '⌘]'],
        ['Outdent', () => onChange(outdent(all, block.id), `Outdented ${name}${carrying}.`, block.id), '⌘['],
        ['Duplicate', () => onChange(duplicate(all, block.id), `Duplicated ${name}${carrying}.`)],
        [
            'Copy link to section',
            () => {
                void navigator.clipboard?.writeText(`{{${block.id}}}`).catch(() => undefined);
                setNote(
                    `Copied a link to ${name}. Pasted into a clause, it becomes a reference that follows the block.`,
                );
            },
        ],
        ['Delete', () => onChange(remove(all, block.id), `Deleted ${name}${carrying}.`)],
    ];

    return (
        <li>
            <div
                id={`block-${block.id}`}
                onDragOver={(event) => {
                    if (locked || !drag.dragging || drag.dragging === block.id) return;
                    event.preventDefault();
                    const box = event.currentTarget.getBoundingClientRect();
                    const at = (event.clientY - box.top) / box.height;
                    const where = at < 0.3 ? 'before' : at > 0.7 || block.kind !== 'clause' ? 'after' : 'inside';
                    if (drag.over?.id !== block.id || drag.over.where !== where) drag.setOver({ id: block.id, where });
                }}
                onDrop={(event) => {
                    event.preventDefault();
                    if (drag.over?.id === block.id) drag.drop(drag.over);
                }}
                className={`group relative flex scroll-mt-6 gap-2 rounded-md py-1 pr-2 hover:bg-stone-50 ${drag.dragging === block.id ? 'opacity-40' : ''} ${drag.over?.id === block.id && drag.over.where === 'inside' ? 'bg-indigo-50 ring-2 ring-indigo-300' : ''}`}
            >
                {drag.over?.id === block.id && drag.over.where !== 'inside' && (
                    <span
                        aria-hidden
                        className={`pointer-events-none absolute right-0 left-6 h-0.5 rounded bg-indigo-500 ${drag.over.where === 'before' ? '-top-0.5' : '-bottom-0.5'}`}
                    />
                )}
                <div className="relative w-6 shrink-0">
                    {block.kind === 'clause' && !locked && (
                        <button
                            type="button"
                            aria-label={`Options for ${name}`}
                            title="Drag to move · click for options"
                            draggable
                            onDragStart={(event) => {
                                event.dataTransfer.effectAllowed = 'move';
                                event.dataTransfer.setData('text/plain', block.id);
                                setMenu(false);
                                drag.setDragging(block.id);
                            }}
                            onDragEnd={() => {
                                drag.setDragging(null);
                                drag.setOver(null);
                            }}
                            onClick={() => setMenu(!menu)}
                            className="cursor-grab rounded px-1 text-stone-400 opacity-0 group-hover:opacity-100 hover:bg-stone-200 focus:opacity-100"
                        >
                            ⋮⋮
                        </button>
                    )}
                    {menu && (
                        <div className="absolute top-7 left-0 z-10 w-64 rounded-md border border-stone-300 bg-white py-1 text-sm shadow-lg">
                            {descendants > 0 && (
                                <p className="px-3 py-1 text-xs text-stone-500">
                                    Acts on {name} and its {descendants} sub-clause{descendants === 1 ? '' : 's'}
                                </p>
                            )}
                            {actions.map(([label, run, keys]) => (
                                <button
                                    key={label}
                                    type="button"
                                    onClick={() => {
                                        setMenu(false);
                                        run();
                                    }}
                                    className={`flex w-full items-center justify-between px-3 py-1.5 text-left hover:bg-stone-100 ${label === 'Delete' ? 'text-red-700' : ''}`}
                                >
                                    {label}
                                    {keys && <kbd className="font-sans text-xs text-stone-400">{keys}</kbd>}
                                </button>
                            ))}
                            <p className="border-t border-stone-200 px-3 pt-1.5 pb-1 text-xs text-stone-500">
                                Drag ⋮⋮ to move. Shortcuts work while editing.
                            </p>
                        </div>
                    )}
                </div>
                <div className="min-w-0 flex-1">
                    {editing === block.id ? (
                        <EditText
                            block={block}
                            all={all}
                            numbers={numbers}
                            onDone={(content) => {
                                setEditing(null);
                                onChange(replaceContent(all, block.id, content), `Edited ${name}.`);
                            }}
                            onRestructure={(move, content) => {
                                const withText = replaceContent(all, block.id, content);
                                const moved = withText && restructure(withText, block.id, move);
                                if (!moved) return setNote(`${name} can't ${move} from here.`);
                                const verb = {
                                    indent: 'Indented',
                                    outdent: 'Outdented',
                                    up: 'Moved up',
                                    down: 'Moved down',
                                };
                                onChange(moved, `${verb[move]} ${name}${carrying} (keyboard).`, block.id);
                            }}
                            onCancel={(discarded) => {
                                setEditing(null);
                                if (discarded > 0) {
                                    setNote(`Discarded ${discarded} change${discarded === 1 ? '' : 's'} to ${name}.`);
                                }
                            }}
                        />
                    ) : (
                        <BlockText
                            block={block}
                            number={number}
                            numbers={numbers}
                            terms={terms}
                            onEdit={() => {
                                if (!editing) return setEditing(block.id);
                                const current = numbers[editing]?.reference ?? 'the open section';
                                setNote(`Finish editing ${current} first: Done or Cancel.`);
                                document.querySelector<HTMLTextAreaElement>('textarea')?.focus();
                            }}
                        />
                    )}
                </div>
            </div>
            {block.children.length > 0 && (
                <div className="ml-6">
                    <BlockList {...props} blocks={block.children} />
                </div>
            )}
        </li>
    );
}

function BlockText({
    block,
    number,
    numbers,
    terms,
    onEdit,
}: {
    block: Block;
    number: Numbered | undefined;
    numbers: Record<string, Numbered>;
    terms: Record<string, Block>;
    onEdit: () => void;
}) {
    const [open, setOpen] = useState<string | null>(null);

    if (block.kind === 'title') {
        return <h2 className="text-xl font-semibold">{plain(block.content, numbers)}</h2>;
    }

    return (
        <div>
            <p className="cursor-text leading-relaxed" onClick={onEdit}>
                {number?.label && <span className="mr-2 font-semibold tabular-nums">{number.label}</span>}
                {block.heading && <span className="mr-1 font-semibold">{block.heading}.</span>}
                {block.content.map((span, index) =>
                    span.type === 'ref' ? (
                        <span key={index} onClick={(event) => event.stopPropagation()}>
                            <SectionRef
                                target={span.target}
                                label={numbers[span.target]?.reference ?? 'missing section'}
                            />
                        </span>
                    ) : (
                        <TermText
                            key={index}
                            text={span.text}
                            terms={terms}
                            open={open}
                            onTerm={(term) => {
                                const opening = open !== term;
                                setOpen(opening ? term : null);
                                if (opening && terms[term]) jumpTo(terms[term].id, { scroll: false });
                            }}
                        />
                    ),
                )}
            </p>
            {open && terms[open] && (
                <div className="mt-2 rounded-md bg-stone-100 px-3 py-2 text-sm">
                    <span className="font-semibold">{open}</span>, defined in{' '}
                    <SectionRef
                        target={terms[open].id}
                        label={numbers[terms[open].id]?.reference ?? 'its definition'}
                    />
                    : {plain(terms[open].content, numbers)}
                </div>
            )}
        </div>
    );
}

/** (ai) Plain text with every use of a defined term shown as a DefinedTerm that opens its definition. */
function TermText({
    text,
    terms,
    open,
    onTerm,
}: {
    text: string;
    terms: Record<string, Block>;
    open: string | null;
    onTerm: (term: string) => void;
}) {
    const names = Object.keys(terms).sort((a, b) => b.length - a.length);
    if (names.length === 0) return <>{text}</>;

    const pattern = new RegExp(`(?<!")\\b(${names.map(escape).join('|')})\\b(?!")`, 'g');
    const parts = text.split(pattern);

    return (
        <>
            {parts.map((part, index) =>
                index % 2 === 1 ? (
                    <DefinedTerm key={index} open={open === part} onClick={() => onTerm(part)}>
                        {part}
                    </DefinedTerm>
                ) : (
                    <span key={index}>{part}</span>
                ),
            )}
        </>
    );
}

/**
 * (ai) Editing shows references as {{2.1}}; typing @ or {{ opens a picker. On save, numbers turn back into ids.
 * Escape closes the picker first. With no changes, Escape closes the editor. With changes, a counter shows how
 * many words changed; the first Escape flashes Cancel and asks once more, and a second Escape within two seconds
 * flashes it again, discards and closes. Cancel is always visible.
 */
function EditText({
    block,
    all,
    numbers,
    onDone,
    onRestructure,
    onCancel,
}: {
    block: Block;
    all: Block[];
    numbers: Record<string, Numbered>;
    onDone: (content: Span[]) => void;
    onRestructure: (move: Move, content: Span[]) => void;
    onCancel: (discarded: number) => void;
}) {
    const [original] = useState(() =>
        block.content
            .map((span) =>
                span.type === 'ref'
                    ? `{{${numbers[span.target]?.reference?.replace('Section ', '') ?? span.target}}}`
                    : span.text,
            )
            .join(''),
    );
    const [text, setText] = useState(original);
    const [picking, setPicking] = useState(false);
    const [armed, setArmed] = useState(false);
    const disarm = useRef<number | undefined>(undefined);
    const changes = useMemo(() => changedWords(original, text), [original, text]);

    const cancelButton = useRef<HTMLButtonElement>(null);
    const flashCancel = () =>
        cancelButton.current?.animate?.(
            [
                { backgroundColor: 'rgb(254 226 226)', boxShadow: '0 0 0 3px rgb(248 113 113)' },
                { backgroundColor: 'white', boxShadow: '0 0 0 1px rgb(214 211 209)' },
            ],
            { duration: 700, easing: 'ease-out' },
        );

    const escape = () => {
        if (picking) return setPicking(false);
        if (changes === 0) return onCancel(0);
        flashCancel();
        if (armed) {
            window.clearTimeout(disarm.current);
            // (ai) Let the flash register before the editor disappears, so it is clear Cancel is what happened.
            window.setTimeout(() => onCancel(changes), 180);
            return;
        }
        setArmed(true);
        disarm.current = window.setTimeout(() => setArmed(false), 2000);
    };

    // (ai) Esc works wherever focus is while this section is open (e.g. after clicking a locked section).
    const latestEscape = useRef(escape);
    latestEscape.current = escape;
    useEffect(() => {
        const onKey = (event: KeyboardEvent) => {
            if (event.key !== 'Escape') return;
            event.preventDefault();
            latestEscape.current();
        };
        document.addEventListener('keydown', onKey);
        return () => document.removeEventListener('keydown', onKey);
    }, []);
    const field = useRef<HTMLTextAreaElement>(null);
    const sections = flatten(all).filter((candidate) => candidate.kind === 'clause' && candidate.id !== block.id);

    const save = () => onDone(toSpans(text, numbers));

    // (ai) The picker opens when the text just before the caret is `@` or `{{`, wherever that is in the clause.
    const trigger = (value: string, caret: number) => /(@|\{\{)$/.exec(value.slice(0, caret))?.[0] ?? null;

    const pick = (target: Block) => {
        const reference = numbers[target.id]?.reference?.replace('Section ', '') ?? target.id;
        const input = field.current;
        const caret = input?.selectionStart ?? text.length;
        const typed = trigger(text, caret) ?? '';
        const inserted = `{{${reference}}}`;
        const next = text.slice(0, caret - typed.length) + inserted + text.slice(caret);
        const after = caret - typed.length + inserted.length;
        setText(next);
        setPicking(false);
        requestAnimationFrame(() => {
            input?.focus();
            input?.setSelectionRange(after, after);
        });
    };

    return (
        <div className="space-y-2">
            <textarea
                ref={field}
                autoFocus
                onFocus={(event) => {
                    const end = event.target.value.length;
                    if (event.target.selectionStart === 0) event.target.setSelectionRange(end, end);
                }}
                value={text}
                rows={3}
                onChange={(event) => {
                    setText(event.target.value);
                    setPicking(trigger(event.target.value, event.target.selectionStart) !== null);
                }}
                onKeyDown={(event) => {
                    if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) save();
                    const move = shortcut(event);
                    if (move && !picking) {
                        event.preventDefault();
                        onRestructure(move, toSpans(text, numbers));
                    }
                }}
                className="block w-full rounded-md border border-stone-300 bg-white px-3 py-2 text-base focus:border-stone-500 focus:ring-2 focus:ring-stone-200 focus:outline-none"
            />
            {picking && (
                <div className="max-h-56 overflow-y-auto rounded-md border border-stone-300 bg-white text-sm shadow-lg">
                    <p className="px-3 py-1 text-xs text-stone-500">
                        Reference a section (kept by block, renumbers itself)
                    </p>
                    {sections.map((section) => (
                        <button
                            key={section.id}
                            type="button"
                            onClick={() => pick(section)}
                            className="block w-full truncate px-3 py-1.5 text-left hover:bg-stone-100"
                        >
                            <span className="font-medium">{numbers[section.id]?.reference}</span>{' '}
                            <span className="text-stone-500">{section.heading ?? plain(section.content, numbers)}</span>
                        </button>
                    ))}
                </div>
            )}
            {/* (ai) One line that never reflows: actions and hint on the left, the word delta reserved on the right. */}
            <div className="flex items-center gap-2">
                <Button onClick={save}>Done</Button>
                <Button ref={cancelButton} variant="secondary" onClick={() => onCancel(changes)}>
                    Cancel
                </Button>
                <span className="min-w-0 flex-1 truncate text-xs text-stone-500" aria-live="polite">
                    {armed ? 'Press Esc again to cancel' : `⌘↵ saves · Esc${changes > 0 ? ' twice' : ''} cancels`}
                </span>
                <span
                    className={`shrink-0 text-xs text-stone-400 tabular-nums ${changes === 0 ? 'invisible' : ''}`}
                    aria-hidden={changes === 0}
                >
                    {changes === 1 ? '1 word changed' : `${changes} words changed`}
                </span>
            </div>
        </div>
    );
}

function Printout({ blocks, numbers }: { blocks: Block[]; numbers: Record<string, Numbered> }) {
    const lines = flatten(blocks).map((block) => {
        const number = numbers[block.id];
        const indent = '    '.repeat(Math.max(0, (number?.depth ?? 1) - 1));
        const heading = block.heading ? `${block.heading}. ` : '';
        return `${indent}${number?.label ? `${number.label} ` : ''}${heading}${plain(block.content, numbers)}`.trimEnd();
    });

    return (
        <Card title="Printout: what is hashed and signed">
            <pre className="overflow-x-auto font-serif text-sm leading-relaxed whitespace-pre-wrap">
                {lines.join('\n')}
            </pre>
            <p className="mt-3 text-xs text-stone-500">
                References become plain words and defined terms are just capitalized words. Nothing is clickable on
                paper.
            </p>
        </Card>
    );
}

// (ai) Tree helpers. Every operation returns a new tree and carries the block's whole subtree with it.

function numberAll(blocks: Block[], path: number[] = [], into: Record<string, Numbered> = {}) {
    let ordinal = 0;
    for (const block of blocks) {
        if (block.kind === 'clause') {
            ordinal += 1;
            const here = [...path, ordinal];
            into[block.id] = { label: label(here), reference: reference(here), depth: here.length };
            numberAll(block.children, here, into);
        } else {
            into[block.id] = { label: null, reference: null, depth: path.length + 1 };
        }
    }
    return into;
}

function label(path: number[]) {
    const last = path[path.length - 1];
    if (path.length === 1) return `${last}.`;
    if (path.length === 2) return `${path[0]}.${last}`;
    return `(${marker(path.length, last)})`;
}

function reference(path: number[]) {
    let text = `Section ${path[0]}`;
    if (path[1] !== undefined) text += `.${path[1]}`;
    path.slice(2).forEach((ordinal, index) => (text += `(${marker(index + 3, ordinal)})`));
    return text;
}

function marker(depth: number, ordinal: number) {
    const letters = String.fromCharCode(97 + ((ordinal - 1) % 26)).repeat(Math.floor((ordinal - 1) / 26) + 1);
    if (depth === 3) return letters;
    if (depth === 4) return roman(ordinal);
    return letters.toUpperCase();
}

function roman(ordinal: number) {
    const numerals: [number, string][] = [
        [10, 'x'],
        [9, 'ix'],
        [5, 'v'],
        [4, 'iv'],
        [1, 'i'],
    ];
    let rest = ordinal;
    let text = '';
    for (const [value, numeral] of numerals) {
        while (rest >= value) {
            text += numeral;
            rest -= value;
        }
    }
    return text;
}

function flatten(blocks: Block[]): Block[] {
    return blocks.flatMap((block) => [block, ...flatten(block.children)]);
}

function countDescendants(block: Block): number {
    return flatten(block.children).length;
}

function plain(content: Span[], numbers: Record<string, Numbered>) {
    return content
        .map((span) => (span.type === 'ref' ? (numbers[span.target]?.reference ?? 'a missing section') : span.text))
        .join('');
}

/** (ai) `"Term" means …` in a clause defines Term. */
function definedTerms(blocks: Block[]) {
    const terms: Record<string, Block> = {};
    for (const block of flatten(blocks)) {
        const first = block.content[0];
        const match = first?.type === 'text' ? /^"([^"]+)" means/.exec(first.text) : null;
        if (match) terms[match[1]] = block;
    }
    return terms;
}

function toSpans(text: string, numbers: Record<string, Numbered>): Span[] {
    const byNumber = Object.fromEntries(
        Object.entries(numbers)
            .filter(([, number]) => number.reference)
            .map(([id, number]) => [number.reference!.replace('Section ', ''), id]),
    );
    return text
        .split(/(\{\{[^}]+\}\})/)
        .filter((part) => part !== '')
        .map((part): Span => {
            const key = /^\{\{(.+)\}\}$/.exec(part)?.[1]?.trim();
            const target = key && (byNumber[key] ?? (numbers[key] ? key : undefined));
            return target ? { type: 'ref', target } : { type: 'text', text: part };
        });
}

type Move = 'indent' | 'outdent' | 'up' | 'down';

/**
 * (ai) Section shortcuts while editing: Cmd/Ctrl+] indents, Cmd/Ctrl+[ outdents, Cmd/Ctrl+Shift+Up/Down moves.
 * Tab is deliberately left alone, so it moves focus to Done and Cancel like any form.
 */
function shortcut(event: { key: string; shiftKey: boolean; metaKey: boolean; ctrlKey: boolean }): Move | null {
    if ((event.metaKey || event.ctrlKey) && !event.shiftKey && event.key === ']') return 'indent';
    if ((event.metaKey || event.ctrlKey) && !event.shiftKey && event.key === '[') return 'outdent';
    if ((event.metaKey || event.ctrlKey) && event.shiftKey && event.key === 'ArrowUp') return 'up';
    if ((event.metaKey || event.ctrlKey) && event.shiftKey && event.key === 'ArrowDown') return 'down';
    return null;
}

function restructure(blocks: Block[], id: string, move: Move): Block[] | null {
    if (move === 'indent') return indent(blocks, id);
    if (move === 'outdent') return outdent(blocks, id);
    return shift(blocks, id, move === 'up' ? -1 : 1);
}

/** (ai) How many words were added or removed between two versions of a clause (a word-level LCS diff). */
function changedWords(before: string, after: string) {
    if (before === after) return 0;
    const a = before.split(/\s+/).filter(Boolean);
    const b = after.split(/\s+/).filter(Boolean);
    const longest = Array.from({ length: a.length + 1 }, () => Array.from({ length: b.length + 1 }, () => 0));
    for (let i = a.length - 1; i >= 0; i--) {
        for (let j = b.length - 1; j >= 0; j--) {
            longest[i][j] = a[i] === b[j] ? longest[i + 1][j + 1] + 1 : Math.max(longest[i + 1][j], longest[i][j + 1]);
        }
    }
    const kept = longest[0][0];
    return Math.max(1, a.length - kept + (b.length - kept));
}

function escape(text: string) {
    return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

/** (ai) Finds the list that holds `id`, so siblings can be reordered; null when absent. */
function locate(blocks: Block[], id: string): { list: Block[]; index: number } | null {
    const index = blocks.findIndex((block) => block.id === id);
    if (index >= 0) return { list: blocks, index };
    for (const block of blocks) {
        const found = locate(block.children, id);
        if (found) return found;
    }
    return null;
}

function parentOf(blocks: Block[], id: string, parent: Block | null = null): Block | null | undefined {
    for (const block of blocks) {
        if (block.id === id) return parent;
        const found = parentOf(block.children, id, block);
        if (found !== undefined) return found;
    }
    return undefined;
}

function shift(blocks: Block[], id: string, by: -1 | 1): Block[] | null {
    const tree = structuredClone(blocks);
    const at = locate(tree, id);
    if (!at) return null;
    const to = at.index + by;
    if (to < 0 || to >= at.list.length) return null;
    [at.list[at.index], at.list[to]] = [at.list[to], at.list[at.index]];
    return tree;
}

function indent(blocks: Block[], id: string): Block[] | null {
    const tree = structuredClone(blocks);
    const at = locate(tree, id);
    if (!at || at.index === 0) return null;
    const previous = at.list[at.index - 1];
    if (previous.kind !== 'clause') return null;
    const [moved] = at.list.splice(at.index, 1);
    previous.children.push(moved);
    return tree;
}

function outdent(blocks: Block[], id: string): Block[] | null {
    const tree = structuredClone(blocks);
    const parent = parentOf(tree, id);
    if (!parent) return null;
    const grand = locate(tree, parent.id);
    const at = locate(tree, id);
    if (!grand || !at) return null;
    const [moved] = at.list.splice(at.index, 1);
    grand.list.splice(grand.index + 1, 0, moved);
    return tree;
}

function duplicate(blocks: Block[], id: string): Block[] | null {
    const tree = structuredClone(blocks);
    const at = locate(tree, id);
    if (!at) return null;
    const copy = structuredClone(at.list[at.index]);
    const renew = (block: Block) => {
        block.id = `${block.id}-copy-${Math.random().toString(36).slice(2, 6)}`;
        block.children.forEach(renew);
    };
    renew(copy);
    at.list.splice(at.index + 1, 0, copy);
    return tree;
}

type DropTarget = { id: string; where: 'before' | 'after' | 'inside' };

function rowRects() {
    const rects = new Map<string, DOMRect>();
    document.querySelectorAll<HTMLElement>('[id^="block-"]').forEach((row) => {
        rects.set(row.id.slice('block-'.length), row.getBoundingClientRect());
    });
    return rects;
}

/** (ai) Moves a section (with its sub-clauses) before, after or into another; never into its own subtree. */
function moveTo(blocks: Block[], id: string, target: DropTarget): Block[] | null {
    const moving = flatten(blocks).find((block) => block.id === id);
    if (!moving || flatten([moving]).some((block) => block.id === target.id)) return null;
    const tree = structuredClone(blocks);
    const from = locate(tree, id);
    if (!from) return null;
    const [moved] = from.list.splice(from.index, 1);
    if (target.where === 'inside') {
        const parent = flatten(tree).find((block) => block.id === target.id);
        if (!parent || parent.kind !== 'clause') return null;
        parent.children.push(moved);
        return tree;
    }
    const to = locate(tree, target.id);
    if (!to) return null;
    to.list.splice(target.where === 'after' ? to.index + 1 : to.index, 0, moved);
    return tree;
}

function remove(blocks: Block[], id: string): Block[] | null {
    const tree = structuredClone(blocks);
    const at = locate(tree, id);
    if (!at) return null;
    at.list.splice(at.index, 1);
    return tree;
}

function replaceContent(blocks: Block[], id: string, content: Span[]): Block[] | null {
    const tree = structuredClone(blocks);
    const at = locate(tree, id);
    if (!at) return null;
    at.list[at.index].content = content;
    return tree;
}
