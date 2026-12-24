import { usePage } from '@inertiajs/react';
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type Dispatch, type SetStateAction } from 'react';

import { changedWords, ClauseEditor, diffWords, shortcut, type Move, type Span, type Start } from './ClauseEditor';
import { holdKeys } from './keyBuffer';
import { EditingHere } from './presence';
import { TableEditor } from './TableEditor';
import { keepHistory, readHistory, type Change } from './undoHistory';
import { KeeperProvider, useKeeper, type Place, type WorkingEdit } from './workingCopy';
import {
    AgreementTable,
    Badge,
    Button,
    Card,
    DefinedTerm,
    jumpTo,
    MenuItem,
    SECTION_GO,
    SectionRef,
    SegmentedControl,
    TextButton,
    ToolButton,
    WordDiff,
    titled,
} from '../ui';
import type { Section, SharedProps, WordChange } from '../ui';

/**
 * (ai) The block editor: the handle and its menu (every action carries the sub-clauses), drag and drop, in-place
 * editing (ClauseEditor) with `@` / `{{` references kept by block id, defined terms that open their definition,
 * keyboard control, undo, a version history for every section with restore, and the printout view.
 *
 * Without `persistence` (the design-language mockup) everything stays on the page. With it (the real editor),
 * every change also goes to `persistence.save` as the whole tree plus a one-line summary, and section histories
 * come from the server's version store. Numbering is computed here for instant feedback; the server compiler, which
 * uses the same rules, is the source of truth for the saved text and its hash.
 */

export interface Block {
    id: string;
    kind: 'title' | 'clause' | 'paragraph' | 'field' | 'change' | 'table';
    heading?: string | null;
    content: Span[];
    children: Block[];
    /** (ai) On a Change: the section of the standard terms it changes, and how. */
    amends?: { target: string; effect: 'replaces' | 'adds_to' | 'removes' } | null;
}

interface Numbered {
    label: string | null;
    reference: string | null;
    depth: number;
}

export type View = 'editor' | 'printout';

/** (ai) One version of one section as the server's history reports it (`documents::SectionRevisionDto`). */
export interface SectionRevision {
    version_id: string;
    number: string;
    published: boolean;
    author: string | null;
    summary: string | null;
    /** (ai) The AI that proposed the change ("claude-code · claude-opus-5-5") when a person accepted it. */
    proposed_by: string | null;
    at: string;
    /** (ai) An entry can stand for a run of one person's saves: when it began, and how many (0 when published). */
    started_at: string;
    saves: number;
    kinds: ('added' | 'removed' | 'reworded' | 'moved')[];
    words: WordChange[];
    content: Span[] | null;
    heading: string | null;
    reference: string | null;
}

export interface Persistence {
    /** (ai) The agreement, which this tab's undo history is kept under. */
    id: string;
    /** (ai) Save the whole tree as the next draft, with a one-line summary of the change. */
    save: (blocks: Block[], summary: string) => void;
    /** (ai) The open section's history from the server, newest first; null while loading. */
    history: SectionRevision[] | null;
    /** (ai) Which section `history` belongs to. */
    historyFor: string | null;
    loadHistory: (sectionId: string) => void;
}

/** (ai) The newest saved tree and the server compiler's numbering of it (`documents::EditorDto`). */
export interface Compiled {
    blocks: Block[];
    sections: Pick<Section, 'id' | 'label' | 'reference' | 'depth'>[];
    /** (ai) The terms the server found defined, and where: what the Defined terms panel lists. */
    terms?: { term: string; section_id: string }[];
}

interface Props {
    blocks: Block[];
    view: View;
    persistence?: Persistence;
    /** (ai) The server's numbering of the newest saved tree; numbers shown come from it whenever it matches. */
    compiled?: Compiled;
    /** (ai) Offered as "Reset" in the mockup only. */
    resetTo?: Block[];
}

export function AgreementEditor({ blocks: initial, view, persistence, resetTo, compiled }: Props) {
    const [blocks, setBlocks] = useState<Block[]>(initial);
    const [editing, setEditing] = useState<string | null>(null);
    // (ai) A clause clicked while another is still saving (click-away flashes Save first) opens as soon as it closes.
    const queued = useRef<string | null>(null);
    // (ai) Where the click landed in each clause, so the cursor opens there rather than at the end.
    const startAt = useRef<Record<string, Start>>({});
    // (ai) The selected section, for working without a mouse: arrows move it, Enter edits it, Esc returns to it.
    const [selected, setSelected] = useState<string | null>(null);
    // (ai) Following a link to a section (or "defined in …") moves the selection there along with the pulse.
    useEffect(() => {
        const onGo = (event: Event) => setSelected((event as CustomEvent<{ blockId: string }>).detail.blockId);
        document.addEventListener(SECTION_GO, onGo);
        return () => document.removeEventListener(SECTION_GO, onGo);
    }, []);
    const closeEditing = (id: string) => {
        const next = queued.current;
        queued.current = null;
        setEditing((current) => (current === id ? next : current));
        // (ai) Closing by keyboard (Esc, ⌘Enter) would leave focus on the page body: put it on the clause's options
        // button instead, as a Change goes back to its Edit button (A11Y-49).
        if (!next) {
            window.requestAnimationFrame(() => {
                if (!document.activeElement || document.activeElement === document.body) {
                    document.getElementById(`options-${id}`)?.focus();
                }
            });
        }
    };
    const [note, setNote] = useState<string | null>(null);
    const me = usePage<SharedProps>().props.viewer?.name ?? 'You';
    const [history, setHistory] = useState<Record<string, Revision[]>>(() => seedHistory(initial));
    // (ai) The newest tree, so a save that lands a moment later (click-away flashes Save first) never overwrites
    // a change made in between.
    const latest = useRef(blocks);

    // (ai) The numbers that get hashed and signed are the server compiler's. While a change is on its way to the
    // server the editor shows its own guess (same rules) so nothing waits; once the save lands, the server's
    // numbering of that exact tree replaces it.
    const [numbers, numbering] = useMemo((): [Record<string, Numbered>, 'server' | 'editor'] => {
        if (!compiled || canonical(compiled.blocks) !== canonical(blocks)) return [numberAll(blocks), 'editor'];
        const fromServer: Record<string, Numbered> = {};
        for (const section of compiled.sections) {
            fromServer[section.id] = { label: section.label, reference: section.reference, depth: section.depth };
        }
        return [fromServer, 'server'];
    }, [blocks, compiled]);
    const terms = useMemo(() => definedTerms(blocks, compiled?.terms), [blocks, compiled?.terms]);

    // (ai) FLIP: remember where every section sat before a change, then glide each one from there to its new place.
    // (ai) After a move, the moved section pulses where it landed and stays softly highlighted (jumpTo).
    const before = useRef<Map<string, DOMRect>>(new Map());
    const landed = useRef<string | null>(null);
    // (ai) Undo history for whole-section changes (moves, edits, deletes). Typing inside an open clause has its own.
    // (ai) Kept for this tab, so ⌘Z still works after a reload.
    const [kept] = useState(() => (persistence ? readHistory(persistence.id, initial) : { past: [], future: [] }));
    const past = useRef<Change[]>(kept.past);
    const future = useRef<Change[]>(kept.future);
    const [, setDepth] = useState(0);
    // (ai) A clause just added and still empty exists only on screen: it is saved (as "Added …") once it has text,
    // and vanishes without a version if it is closed empty. Undo goes back to the tree from before it was added.
    const tentative = useRef<{ id: string; before: Block[] } | null>(null);
    const show = (next: Block[], kind: string | undefined, moved?: string | null) => {
        const previous = tentative.current?.before ?? latest.current;
        if (!persistence) setHistory((current) => stamp(current, previous, next, me, kind, moved ?? undefined));
        before.current = rowRects();
        landed.current = moved ?? null;
        latest.current = next;
        setBlocks(next);
        if (persistence) keepHistory(persistence.id, next, past.current, future.current);
    };
    const act: Act = (update, message, moved, kind) => {
        const current = latest.current;
        const next = typeof update === 'function' ? update(current) : update;
        if (!next) return setNote('That move is not possible here.');
        if (JSON.stringify(next) === JSON.stringify(current)) return;
        past.current.push({ blocks: tentative.current?.before ?? current, message, moved });
        future.current = [];
        setDepth(past.current.length);
        show(next, kind, moved);
        tentative.current = null;
        setNote(message);
        persistence?.save(next, summarize(message));
    };
    const undo = () => {
        const change = past.current.pop();
        if (!change) return;
        future.current.push({ ...change, blocks: latest.current });
        setDepth(past.current.length);
        show(change.blocks, `Undo: ${change.message}`, change.moved);
        setNote(`Undid: ${change.message}`);
        persistence?.save(change.blocks, summarize(`Undid: ${change.message}`));
    };
    const redo = () => {
        const change = future.current.pop();
        if (!change) return;
        past.current.push({ ...change, blocks: latest.current });
        setDepth(past.current.length);
        show(change.blocks, `Redo: ${change.message}`, change.moved);
        setNote(`Redid: ${change.message}`);
        persistence?.save(change.blocks, summarize(`Redid: ${change.message}`));
    };
    const keys = useRef({ undo, redo, editing });
    keys.current = { undo, redo, editing };
    useEffect(() => {
        const onKey = (event: KeyboardEvent) => {
            if (!(event.metaKey || event.ctrlKey) || event.key.toLowerCase() !== 'z' || keys.current.editing) return;
            event.preventDefault();
            if (event.shiftKey) keys.current.redo();
            else keys.current.undo();
        };
        document.addEventListener('keydown', onKey);
        return () => document.removeEventListener('keydown', onKey);
    }, []);

    const editable = () =>
        flatten(latest.current)
            .filter((block) => block.kind !== 'title')
            .map((block) => block.id);
    const neighbour = (id: string, step: 1 | -1) => {
        const order = editable();
        return order[order.indexOf(id) + step] ?? null;
    };
    const openSection = (id: string, at: Start) => {
        holdKeys();
        startAt.current[id] = at;
        setSelected(id);
        setEditing(id);
    };
    const leave = (id: string, direction: 'up' | 'down', content: Span[], heading: string | null) => {
        const next = neighbour(id, direction === 'up' ? -1 : 1);
        const fresh = tentative.current?.id === id;
        if (fresh && content.length === 0 && !heading) {
            const fallback = neighbour(id, -1);
            clauses.discard(id);
            if (next) openSection(next, direction === 'up' ? 'end' : 1);
            else {
                setEditing(null);
                setSelected(fallback);
            }
            return;
        }
        act(
            (current) => replaceContent(current, id, content, heading),
            describeEdit(latest.current, id, content, heading, fresh),
        );
        if (next) openSection(next, direction === 'up' ? 'end' : 1);
        else {
            setEditing(null);
            setSelected(id);
        }
    };
    const nameOf = (id: string) => numberAll(latest.current)[id]?.reference ?? 'the section';
    const clauses: Clauses = {
        isNew: (id) => tentative.current?.id === id,
        add: (anchor, where, kind = 'clause') => {
            const block: Block = { id: newId(), kind, content: [], children: [] };
            const baseline = tentative.current?.before ?? latest.current;
            const next = insert(latest.current, anchor, where, block);
            if (!next) return;
            tentative.current = { id: block.id, before: baseline };
            before.current = rowRects();
            latest.current = next;
            setBlocks(next);
            openSection(block.id, 'end');
        },
        discard: (id) => {
            const fresh = tentative.current;
            if (fresh?.id !== id) return false;
            tentative.current = null;
            before.current = rowRects();
            latest.current = fresh.before;
            setBlocks(fresh.before);
            return true;
        },
        split: (id, head, tail, heading) => {
            const has = locate(latest.current, id);
            const block = has?.list[has.index];
            if (!block) return;
            const where = block.children.length > 0 ? 'first-child' : 'after';
            const fresh = clauses.isNew(id);
            if (tail.length === 0) {
                if (head.length > 0 || heading) {
                    act(
                        (current) => replaceContent(current, id, head, heading),
                        describeEdit(latest.current, id, head, heading, fresh),
                    );
                }
                return clauses.add(id, where);
            }
            const added: Block = { id: newId(), kind: 'clause', content: tail, children: [] };
            const name = nameOf(id);
            act(
                (current) => insert(replaceContent(current, id, head, heading) ?? current, id, where, added),
                fresh ? `Added ${name} and the clause after it.` : `Split ${name} in two.`,
            );
            openSection(added.id, 1);
        },
        // (ai) The first pasted paragraph joins this clause at the caret; each other becomes a clause of its own, nested
        // under the one before when its level is deeper, and the text after the caret ends the last one (ED-9/10).
        paste: (id, head, tail, heading, pasted) => {
            const [first, ...rest] = pasted;
            const joined = [
                ...head,
                ...(head.length > 0 ? [{ type: 'text', text: ' ' } as Span] : []),
                ...first.content,
            ];
            const ownHeading = heading ?? (head.length === 0 ? first.heading : null);
            const added = rest.map((each): Block => ({
                id: newId(),
                kind: 'clause',
                ...(each.heading ? { heading: each.heading } : {}),
                content: each.content,
                children: [],
            }));
            const last = added.at(-1);
            if (last && tail.length > 0) last.content = [...last.content, { type: 'text', text: ' ' }, ...tail];
            act(
                (current) => {
                    let tree = replaceContent(current, id, last ? joined : [...joined, ...tail], ownHeading);
                    const parents: Record<number, string> = { 1: id };
                    rest.forEach((each, index) => {
                        if (!tree) return;
                        const parent = parents[each.level - 1];
                        const block = added[index];
                        tree =
                            each.level > 1 && parent
                                ? insert(tree, parent, 'last-child', block)
                                : insert(tree, parents[Math.min(each.level, 1)], 'after', block);
                        parents[each.level] = block.id;
                        for (const deeper of Object.keys(parents).map(Number)) {
                            if (deeper > each.level) delete parents[deeper];
                        }
                    });
                    return tree;
                },
                `Pasted ${pasted.length} paragraphs into ${nameOf(id)} and ${rest.length} new clause${rest.length === 1 ? '' : 's'}.`,
            );
            setEditing(null);
        },
        // (ai) Backspace at the start: this clause's text joins the end of the one before, its sub-clauses go with it,
        // and the cursor sits where the two meet, as in Word (ED-11). A clause with a heading isn't joined.
        join: (id, content) => {
            const previous = neighbour(id, -1);
            const before = previous ? locate(latest.current, previous) : null;
            const here = locate(latest.current, id);
            const prior = before?.list[before.index];
            const self = here?.list[here.index];
            if (!previous || !prior || !self) return setEditing(null);
            const meet = 1 + prior.content.reduce((at, span) => at + (span.type === 'text' ? span.text.length : 1), 0);
            const space: Span[] = prior.content.length > 0 && content.length > 0 ? [{ type: 'text', text: ' ' }] : [];
            act(
                (current) => {
                    const tree = replaceContent(current, previous, [...prior.content, ...space, ...content]);
                    const without = tree && remove(tree, id);
                    if (!without) return null;
                    return self.children.reduce<Block[] | null>(
                        (built, child) => (built ? insert(built, previous, 'last-child', child) : built),
                        without,
                    );
                },
                `Joined ${nameOf(id)} to ${nameOf(previous)}.`,
            );
            openSection(previous, meet + space.length);
        },
        removeEmpty: (id) => {
            const previous = neighbour(id, -1);
            if (!clauses.discard(id)) act((current) => remove(current, id), `Deleted ${nameOf(id)}.`);
            if (previous) openSection(previous, 'end');
            else {
                setEditing(null);
                setSelected(null);
            }
        },
    };
    const selection = useRef({ selected, editing, act, openSection });
    selection.current = { selected, editing, act, openSection };
    useEffect(() => {
        const onKey = (event: KeyboardEvent) => {
            const { selected, editing, act, openSection } = selection.current;
            const target = event.target as HTMLElement | null;
            if (editing || target?.closest('input, textarea, select, [contenteditable="true"]')) return;
            const order = editable();
            const plainKey = !event.metaKey && !event.ctrlKey && !event.altKey && !event.shiftKey;
            if (plainKey && (event.key === 'ArrowDown' || event.key === 'ArrowUp')) {
                event.preventDefault();
                const step = event.key === 'ArrowDown' ? 1 : -1;
                const at = selected ? order.indexOf(selected) : -1;
                const index = at < 0 ? (step === 1 ? 0 : order.length - 1) : at + step;
                const next = order[Math.min(order.length - 1, Math.max(0, index))];
                setSelected(next);
                document.getElementById(`block-${next}`)?.scrollIntoView({ block: 'nearest' });
                return;
            }
            if (!selected) return;
            if (plainKey && event.key === 'Enter') {
                event.preventDefault();
                return openSection(selected, 'end');
            }
            if (plainKey && event.key === 'Escape') return setSelected(null);
            const move = shortcut(event);
            if (move) {
                event.preventDefault();
                const name = numberAll(latest.current)[selected]?.reference ?? 'the section';
                const verb = { indent: 'Indented', outdent: 'Outdented', up: 'Moved up', down: 'Moved down' };
                act((current) => restructure(current, selected, move), `${verb[move]} ${name} (keyboard).`, selected);
            }
        };
        document.addEventListener('keydown', onKey);
        return () => document.removeEventListener('keydown', onKey);
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);
    useLayoutEffect(() => {
        const old = before.current;
        before.current = new Map();
        const moved = landed.current;
        landed.current = null;
        if (moved) window.setTimeout(() => jumpTo(moved, { scroll: false, select: true }), 260);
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
        const moved = moveTo(latest.current, id, target);
        const name = numbers[id]?.reference ?? 'the section';
        const place = { before: 'before', after: 'after', inside: 'into' }[target.where];
        act(moved, `Moved ${name} ${place} ${numbers[target.id]?.reference ?? 'the section'} (drag).`, id);
    };

    // (ai) The section editors' typing goes to the page's keeper with where the section sits.
    const outerKeeper = useKeeper();
    const placedKeeper = useMemo(
        () => ({
            ...outerKeeper,
            report: (id: string, edit: WorkingEdit) => outerKeeper.report(id, edit, placeOf(latest.current, id)),
        }),
        // eslint-disable-next-line react-hooks/exhaustive-deps
        [outerKeeper],
    );

    return (
        <KeeperProvider value={placedKeeper}>
            {/* (ai) Which numbering is on screen, for checks: the server's, or the editor's guess while saving. */}
            <span hidden data-numbering={numbering} />
            {/* (ai) Always mounted, so each note (an indent, a move, an undo) is spoken (A11Y-46, ED-7 review). */}
            <p role="status" className="sr-only">
                {note}
            </p>
            {!note && past.current.length > 0 && !editing && (
                <p className="mb-4 text-sm text-ink-2">
                    Last change: {past.current[past.current.length - 1].message}{' '}
                    <TextButton onClick={undo} className="font-medium">
                        Undo
                    </TextButton>
                    <span className="text-ink-3"> (⌘Z)</span>
                </p>
            )}
            {note && (
                <p className="mb-4 text-sm text-ink-2">
                    {note}
                    {past.current.length > 0 && !editing && (
                        <>
                            {' '}
                            <TextButton onClick={undo} className="font-medium">
                                Undo
                            </TextButton>
                            <span className="text-ink-3"> (⌘Z)</span>
                        </>
                    )}
                </p>
            )}

            {view === 'editor' ? (
                <Card>
                    <BlockList
                        blocks={blocks}
                        all={blocks}
                        numbers={numbers}
                        terms={terms}
                        editing={editing}
                        setEditing={setEditing}
                        closeEditing={closeEditing}
                        queueEdit={(id) => (queued.current = id)}
                        startAt={startAt}
                        selected={selected}
                        select={setSelected}
                        leave={leave}
                        clauses={clauses}
                        onChange={act}
                        history={history}
                        persistence={persistence}
                        setNote={setNote}
                        drag={{ dragging, setDragging, over, setOver, drop }}
                    />
                </Card>
            ) : (
                <Printout blocks={blocks} numbers={numbers} />
            )}

            <div className="mt-6 flex flex-wrap items-center gap-3 text-sm text-ink-2">
                {view === 'editor' && (
                    <Button
                        variant="secondary"
                        disabled={editing !== null}
                        onClick={() => clauses.add(lastClauseBeforeClosing(latest.current), 'after')}
                    >
                        Add a clause
                    </Button>
                )}
                {view === 'editor' && (
                    <Button
                        variant="secondary"
                        disabled={editing !== null}
                        onClick={() => clauses.add(lastClauseBeforeClosing(latest.current), 'after', 'table')}
                    >
                        Add a table
                    </Button>
                )}
                {view === 'editor' && editing !== null && (
                    <span className="text-xs text-ink-3">Save or close the open section to add another.</span>
                )}
                <Badge>
                    {Object.keys(terms).length} defined term{Object.keys(terms).length === 1 ? '' : 's'}
                </Badge>
                {resetTo && (
                    <Button
                        variant="secondary"
                        disabled={editing !== null}
                        onClick={() => act(resetTo, 'Back to the sample agreement.')}
                    >
                        Reset mockup
                    </Button>
                )}
            </div>
        </KeeperProvider>
    );
}

/** (ai) Switches between editing and the printout (the plain text that is hashed and signed). */
export function ViewToggle({ view, setView }: { view: View; setView: (view: View) => void }) {
    return (
        <SegmentedControl
            label="View"
            value={view}
            onChange={setView}
            options={[
                { value: 'editor', label: 'Editor' },
                { value: 'printout', label: 'Printout' },
            ]}
        />
    );
}

/** (ai) Notes read like "Moved Section 3 up (keyboard)."; a version summary drops the trailing full stop. */
function summarize(message: string) {
    return message.replace(/\.$/, '').slice(0, 200);
}

interface ListProps {
    blocks: Block[];
    all: Block[];
    numbers: Record<string, Numbered>;
    terms: Record<string, Block>;
    editing: string | null;
    setEditing: Dispatch<SetStateAction<string | null>>;
    closeEditing: (id: string) => void;
    queueEdit: (id: string) => void;
    startAt: { current: Record<string, Start> };
    selected: string | null;
    select: (id: string | null) => void;
    leave: (id: string, direction: 'up' | 'down', content: Span[], heading: string | null) => void;
    clauses: Clauses;
    onChange: Act;
    history: Record<string, Revision[]>;
    persistence?: Persistence;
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
    const {
        all,
        numbers,
        terms,
        editing,
        setEditing,
        closeEditing,
        queueEdit,
        startAt,
        selected,
        select,
        leave,
        clauses,
        onChange,
        history,
        persistence,
        setNote,
        drag,
    } = props;
    const [showHistory, setShowHistory] = useState(false);
    const revisions = history[block.id] ?? [];
    const toggleHistory = () => {
        const opening = !showHistory;
        setShowHistory(opening);
        if (opening) persistence?.loadHistory(block.id);
    };
    const [menu, setMenu] = useState(false);
    // (ai) While a section is being edited, nothing else can be moved: one change at a time keeps undo and the
    // numbers the open clause shows simple. Clicking another clause saves this one first (click away saves).
    const locked = editing !== null;
    useEffect(() => {
        if (locked) setMenu(false);
    }, [locked]);
    useEffect(() => {
        if (locked) setShowHistory(false);
    }, [locked]);
    const number = numbers[block.id];
    const descendants = countDescendants(block);
    const carrying = descendants > 0 ? ` with its ${descendants} sub-clause${descendants === 1 ? '' : 's'}` : '';
    const name =
        number?.reference ??
        (block.kind === 'title' ? 'the title' : block.kind === 'table' ? 'the table' : 'this block');

    const every: [string, () => void, string?][] = [
        ['Move up', () => onChange(shift(all, block.id, -1), `Moved ${name}${carrying} up.`, block.id), '⌘⇧↑'],
        ['Move down', () => onChange(shift(all, block.id, 1), `Moved ${name}${carrying} down.`, block.id), '⌘⇧↓'],
        ['Indent', () => onChange(indent(all, block.id), `Indented ${name}${carrying}.`, block.id), '⌘]'],
        ['Outdent', () => onChange(outdent(all, block.id), `Outdented ${name}${carrying}.`, block.id), '⌘['],
        ['Add clause below', () => clauses.add(block.id, 'after'), 'Enter at the end'],
        ['Add sub-clause', () => clauses.add(block.id, 'last-child')],
        ['Add table', () => clauses.add(block.id, 'last-child', 'table')],
        [
            block.heading ? 'Edit heading' : 'Add heading',
            () => {
                holdKeys();
                startAt.current[block.id] = 'heading';
                select(block.id);
                setEditing(block.id);
            },
        ],
        ['Duplicate', () => onChange(duplicate(all, block.id), `Duplicated ${name}${carrying}.`)],
        ['Version history', toggleHistory, persistence ? undefined : `v${revisions.length}`],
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
    // (ai) A table has no number, heading or sub-clauses, and its shortcuts would clash with typing in a cell.
    const forTables = ['Move up', 'Move down', 'Indent', 'Outdent', 'Add clause below', 'Duplicate', 'Version history'];
    const actions: typeof every =
        block.kind === 'table'
            ? every
                  .filter(([label]) => forTables.includes(label) || label === 'Delete')
                  .map(([label, run]) => [label, run])
            : every;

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
                className={`group relative flex scroll-mt-6 gap-2 rounded-md py-1 pr-2 hover:bg-surface-muted ${drag.dragging === block.id ? 'opacity-40' : ''} ${drag.over?.id === block.id && drag.over.where === 'inside' ? 'bg-accent-soft ring-2 ring-accent-line' : ''} ${selected === block.id && editing !== block.id ? 'bg-surface-muted edge-accent' : ''}`}
            >
                {drag.over?.id === block.id && drag.over.where !== 'inside' && (
                    <span
                        aria-hidden
                        className={`pointer-events-none absolute right-0 left-6 h-0.5 rounded-sm bg-accent ${drag.over.where === 'before' ? '-top-0.5' : '-bottom-0.5'}`}
                    />
                )}
                <div className="relative w-6 shrink-0">
                    {(block.kind === 'clause' || block.kind === 'table') && !locked && (
                        <ToolButton
                            tone="quiet"
                            id={`options-${block.id}`}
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
                            className="cursor-grab opacity-0 group-hover:opacity-100 hover:bg-line-soft focus:opacity-100"
                        >
                            ⋮⋮
                        </ToolButton>
                    )}
                    {menu && (
                        <div className="absolute top-7 left-0 z-10 w-64 rounded-md border border-line bg-surface py-1 text-sm shadow-pop">
                            {descendants > 0 && (
                                <p className="px-3 py-1 text-xs text-ink-3">
                                    Acts on {name} and its {descendants} sub-clause{descendants === 1 ? '' : 's'}
                                </p>
                            )}
                            {actions.map(([label, run, keys]) => (
                                <MenuItem
                                    tone={label === 'Delete' ? 'danger' : 'neutral'}
                                    shortcut={keys}
                                    key={label}
                                    onClick={() => {
                                        setMenu(false);
                                        run();
                                    }}
                                >
                                    {label}
                                </MenuItem>
                            ))}
                            <p className="border-t border-line-soft px-3 pt-1.5 pb-1 text-xs text-ink-3">
                                Drag ⋮⋮ to move. Shortcuts work while editing. ⌘Z undoes.
                            </p>
                        </div>
                    )}
                </div>
                {!locked && (persistence || revisions.length > 1) && (
                    <ToolButton
                        tone="quiet"
                        onClick={toggleHistory}
                        title="Version history"
                        aria-label={`Version history of ${name}`}
                        className="order-last mt-1 shrink-0 self-start tabular-nums opacity-0 group-hover:opacity-100 focus:opacity-100"
                    >
                        {persistence ? 'history' : `v${revisions.length}`}
                    </ToolButton>
                )}
                <EditingHere id={block.id} className="pointer-events-none absolute -top-2 right-2 z-10" />
                <div className="min-w-0 flex-1">
                    {editing === block.id && block.kind === 'table' ? (
                        <TableEditor
                            blockId={block.id}
                            text={plain(block.content, numbers)}
                            startAt={Number(startAt.current[block.id]) || 0}
                            onSave={(text) => {
                                closeEditing(block.id);
                                if (!text && clauses.discard(block.id)) return;
                                if (!text) return onChange(remove(all, block.id), 'Deleted the table.');
                                const content: Span[] = [{ type: 'text', text }];
                                onChange(
                                    (current) => replaceContent(current, block.id, content),
                                    clauses.isNew(block.id) ? 'Added a table.' : 'Edited the table.',
                                );
                            }}
                            onCancel={() => {
                                closeEditing(block.id);
                                if (clauses.discard(block.id)) return select(null);
                                select(block.id);
                            }}
                        />
                    ) : editing === block.id ? (
                        <ClauseEditor
                            blockId={block.id}
                            key={Object.values(numbers)
                                .map((each) => each.reference)
                                .join('|')}
                            lead={
                                <>
                                    {number?.label && (
                                        <span className="mr-2 font-semibold tabular-nums">{number.label}</span>
                                    )}
                                </>
                            }
                            spans={block.content}
                            heading={block.kind === 'clause' ? (block.heading ?? null) : undefined}
                            startAt={startAt.current[block.id] ?? 'end'}
                            label={(id) => numbers[id]?.reference ?? 'missing section'}
                            sections={flatten(all)
                                .filter((each) => each.kind === 'clause' && each.id !== block.id)
                                .map((each) => ({
                                    id: each.id,
                                    reference: numbers[each.id]?.reference ?? each.id,
                                    summary: each.heading ?? plain(each.content, numbers),
                                }))}
                            terms={Object.keys(terms)}
                            onSave={(content, heading) => {
                                closeEditing(block.id);
                                if (content.length === 0 && !heading && clauses.discard(block.id)) return;
                                onChange(
                                    (current) => replaceContent(current, block.id, content, heading),
                                    describeEdit(all, block.id, content, heading, clauses.isNew(block.id)),
                                );
                            }}
                            onSplit={
                                block.kind === 'clause'
                                    ? (head, tail, heading) => clauses.split(block.id, head, tail, heading)
                                    : undefined
                            }
                            canOutdent={(numbers[block.id]?.depth ?? 1) > 1}
                            onPasteClauses={
                                block.kind === 'clause'
                                    ? (head, tail, heading, pasted) =>
                                          clauses.paste(block.id, head, tail, heading, pasted)
                                    : undefined
                            }
                            onJoinPrevious={
                                block.kind === 'clause' && !block.heading
                                    ? (content) => clauses.join(block.id, content)
                                    : undefined
                            }
                            onRemoveEmpty={
                                // (ai) Only a bare clause: an empty one with a heading or sub-clauses (like
                                // "Definitions") is a section title, and Backspace must not take its children with it.
                                block.children.length === 0 && !block.heading
                                    ? () => clauses.removeEmpty(block.id)
                                    : undefined
                            }
                            onRestructure={(move, content, heading, at) => {
                                // (ai) Reopen where the caret was (the start, after Tab), not at the end (A11Y-48).
                                if (at !== undefined) {
                                    startAt.current[block.id] = at;
                                    holdKeys();
                                }
                                const moved = restructure(
                                    replaceContent(all, block.id, content, heading) ?? all,
                                    block.id,
                                    move,
                                );
                                if (!moved) {
                                    onChange(
                                        (current) => replaceContent(current, block.id, content, heading),
                                        describeEdit(all, block.id, content, heading, false),
                                    );
                                    return setNote(`${name} can't ${move} from here.`);
                                }
                                const verb = {
                                    indent: 'Indented',
                                    outdent: 'Outdented',
                                    up: 'Moved up',
                                    down: 'Moved down',
                                };
                                // (ai) Says where it went, so a screen reader hears more than silence (ED-7 review).
                                const now = numberAll(moved)[block.id]?.reference;
                                const said = `${verb[move]} ${name}${carrying}${now && now !== name ? `: now ${now}` : ''} (keyboard).`;
                                onChange(moved, said, block.id);
                                // (ai) Spoken once focus has settled back in the clause, or the re-read drowns it out.
                                setNote('');
                                window.setTimeout(() => setNote(said), 450);
                            }}
                            onLeave={(direction, content, heading) => leave(block.id, direction, content, heading)}
                            onCancel={(discarded) => {
                                closeEditing(block.id);
                                if (clauses.discard(block.id)) return select(null);
                                select(block.id);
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
                            onEdit={(position) => {
                                holdKeys();
                                startAt.current[block.id] = position;
                                select(block.id);
                                if (editing) queueEdit(block.id);
                                else setEditing(block.id);
                            }}
                        />
                    )}
                </div>
            </div>
            {showHistory && (
                <VersionHistory
                    name={name}
                    entries={
                        persistence
                            ? persistence.historyFor === block.id
                                ? serverEntries(persistence.history ?? [], numbers)
                                : []
                            : localEntries(revisions, numbers)
                    }
                    loading={Boolean(persistence) && (persistence?.historyFor !== block.id || !persistence?.history)}
                    onClose={() => setShowHistory(false)}
                    onRestore={(entry) =>
                        onChange(
                            (current) => restoreTo(current, block.id, entry),
                            `Restored ${name} to ${entry.label}.`,
                            undefined,
                            `Restored to ${entry.label}`,
                        )
                    }
                />
            )}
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
    onEdit: (position: Start) => void;
}) {
    const [open, setOpen] = useState<string | null>(null);

    if (block.kind === 'title') {
        return <h2 className="text-lg font-semibold">{plain(block.content, numbers)}</h2>;
    }

    if (block.kind === 'table') {
        return (
            <div className="flex items-start gap-3 py-1">
                <div
                    className="min-w-0 flex-1 cursor-text"
                    onClick={(event) => {
                        // (ai) Opens on the cell that was clicked, counted across then down.
                        const cell = (event.target as HTMLElement).closest<HTMLTableCellElement>('td, th');
                        const row = cell?.parentElement as HTMLTableRowElement | undefined;
                        onEdit(cell && row ? row.rowIndex * row.cells.length + cell.cellIndex : 0);
                    }}
                >
                    <AgreementTable text={plain(block.content, numbers)} />
                </div>
                {/* (ai) The way in by keyboard and screen reader; a click on the table opens it too. */}
                <TextButton onClick={() => onEdit(0)} aria-label="Edit the table" className="text-sm font-medium">
                    Edit
                </TextButton>
            </div>
        );
    }

    return (
        <div>
            <p
                className="cursor-text leading-relaxed"
                onClick={(event) => onEdit(clickedPosition(event, block.content))}
            >
                {number?.label && <span className="mr-2 font-semibold tabular-nums">{number.label}</span>}
                {block.heading && (
                    <span data-heading className="mr-1 font-semibold">
                        {titled(block.heading)}
                    </span>
                )}
                {block.content.map((span, index) =>
                    span.type === 'ref' ? (
                        <span key={index} data-span={index} onClick={(event) => event.stopPropagation()}>
                            <SectionRef
                                target={span.target}
                                label={numbers[span.target]?.reference ?? 'missing section'}
                            />
                        </span>
                    ) : (
                        <span key={index} data-span={index}>
                            <TermText
                                text={span.text}
                                terms={terms}
                                open={open}
                                onTerm={(term) => {
                                    const opening = open !== term;
                                    setOpen(opening ? term : null);
                                    if (opening && terms[term]) jumpTo(terms[term].id, { scroll: false });
                                }}
                            />
                        </span>
                    ),
                )}
                {/* (ai) An empty clause says what to do, as a placeholder: none of it is text (ED-6). A heading over
                    sub-clauses is complete without text of its own (an imported contract's "1. Services"). */}
                {block.children.length === 0 &&
                    block.content.every((span) => span.type === 'text' && span.text.trim() === '') && (
                        <span className="text-ink-3">Click here to start writing. Enter adds the next clause.</span>
                    )}
            </p>
            {open && terms[open] && (
                <div className="mt-2 rounded-md bg-surface-muted px-3 py-2 text-sm">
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

/** (ai) "Shoot Day" for "Shoot Days", "Party" for "Parties"; null for a term that isn't plural. */
export function singularOf(term: string): string | null {
    if (term.endsWith('ies')) return `${term.slice(0, -3)}y`;
    if (term.endsWith('s') && !term.endsWith('ss')) return term.slice(0, -1);
    return null;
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
    // (ai) A plural term used in the singular ("a Shoot Day" for "Shoot Days") is that term too (ED-12).
    const alias = new Map<string, string>();
    for (const name of Object.keys(terms)) {
        alias.set(name, name);
        const one = singularOf(name);
        if (one && !alias.has(one)) alias.set(one, name);
    }
    const names = [...alias.keys()].sort((a, b) => b.length - a.length);
    if (names.length === 0) return <>{text}</>;

    const pattern = new RegExp(`(?<!["“])\\b(${names.map(escape).join('|')})\\b(?!["”])`, 'g');
    const parts = text.split(pattern);

    return (
        <>
            {parts.map((part, index) =>
                index % 2 === 1 ? (
                    <DefinedTerm
                        key={index}
                        open={open === (alias.get(part) ?? part)}
                        onClick={() => onTerm(alias.get(part) ?? part)}
                    >
                        {part}
                    </DefinedTerm>
                ) : (
                    <span key={index}>{part}</span>
                ),
            )}
        </>
    );
}

/** (ai) One row of a section's history, whether it came from the page (mockup) or from the server. */
interface HistoryEntry {
    key: string;
    label: string;
    published: boolean;
    current: boolean;
    author: string;
    proposedBy?: string | null;
    at: string | number;
    /** (ai) When a run of saves began, if the entry covers more than one. */
    from?: string;
    what: string;
    words: WordChange[] | null;
    text: string;
    content: Span[] | null;
    heading: string | null | undefined;
}

function localEntries(revisions: Revision[], numbers: Record<string, Numbered>): HistoryEntry[] {
    return [...revisions].reverse().map((revision) => {
        const previous = revisions[revision.version - 2];
        const changed = previous && JSON.stringify(previous.content) !== JSON.stringify(revision.content);
        return {
            key: String(revision.version),
            label: `v${revision.version}`,
            published: false,
            current: revision.version === revisions.length,
            author: revision.author,
            at: revision.at,
            what: revision.what,
            words: changed ? diffWords(plain(previous.content, numbers), plain(revision.content, numbers)) : null,
            text: plain(revision.content, numbers),
            content: revision.content,
            heading: revision.heading,
        };
    });
}

function serverEntries(revisions: SectionRevision[], numbers: Record<string, Numbered>): HistoryEntry[] {
    const kind = { added: 'Added', removed: 'Removed', reworded: 'Reworded', moved: 'Moved' };
    return revisions.map((revision, index) => ({
        key: revision.version_id,
        // (ai) Drafts are working saves, not versions anyone cites: they read as "Draft", not by number.
        label: revision.published ? `Published ${revision.number}` : 'Draft',
        published: revision.published,
        current: index === 0,
        author: revision.author ?? 'Someone',
        proposedBy: revision.proposed_by,
        at: revision.at,
        from: revision.saves > 1 ? revision.started_at : undefined,
        what:
            revision.published && revision.kinds.length === 0
                ? 'Published'
                : (revision.summary ?? (revision.kinds.map((each) => kind[each]).join(', ') || 'Saved')),
        words: revision.words.length > 0 ? revision.words : null,
        text: revision.content ? plain(revision.content, numbers) : '(removed)',
        content: revision.content,
        heading: revision.heading,
    }));
}

/** (ai) Every version of one section, newest first: who changed it, when, what changed, and a way back. */
function VersionHistory({
    name,
    entries,
    loading,
    onClose,
    onRestore,
}: {
    name: string;
    entries: HistoryEntry[];
    loading: boolean;
    onClose: () => void;
    onRestore: (entry: HistoryEntry) => void;
}) {
    return (
        <div className="mt-1 mb-3 ml-8 rounded-md border border-line-soft bg-surface-muted p-3 text-sm">
            <div className="mb-2 flex items-center justify-between">
                <p className="font-semibold text-ink-2">Version history · {name}</p>
                <ToolButton onClick={onClose}>Close</ToolButton>
            </div>
            {loading && <p className="text-ink-3">Loading…</p>}
            <ol className="space-y-3">
                {entries.map((entry) => (
                    <li key={entry.key} className="border-t border-line-soft pt-2 first:border-0 first:pt-0">
                        <div className="flex flex-wrap items-center gap-2 text-xs text-ink-3">
                            <Badge tone={entry.current || entry.published ? 'info' : 'neutral'}>{entry.label}</Badge>
                            <span className="font-medium text-ink-2">{entry.author}</span>
                            {entry.proposedBy && (
                                <span
                                    className="inline-flex items-center gap-1"
                                    title="An AI proposed this change; the person named accepted it."
                                >
                                    <Badge>AI</Badge>
                                    proposed by {entry.proposedBy}
                                </span>
                            )}
                            <span>
                                {entry.from &&
                                    `${new Date(entry.from).toLocaleString([], {
                                        month: 'short',
                                        day: 'numeric',
                                        hour: '2-digit',
                                        minute: '2-digit',
                                    })} – `}
                                {new Date(entry.at).toLocaleString(
                                    [],
                                    entry.from
                                        ? { hour: '2-digit', minute: '2-digit' }
                                        : {
                                              month: 'short',
                                              day: 'numeric',
                                              hour: '2-digit',
                                              minute: '2-digit',
                                              second: '2-digit',
                                          },
                                )}
                            </span>
                            <span>· {entry.what}</span>
                            {entry.current ? (
                                <span className="ml-auto">Current</span>
                            ) : entry.content ? (
                                <TextButton onClick={() => onRestore(entry)} className="ml-auto font-medium text-ink-2">
                                    Restore this version
                                </TextButton>
                            ) : null}
                        </div>
                        <div className="mt-1 text-ink-2">
                            {entry.words ? (
                                <WordDiff words={entry.words} />
                            ) : (
                                <p className="text-ink-3">{entry.text || '(no text)'}</p>
                            )}
                        </div>
                    </li>
                ))}
            </ol>
        </div>
    );
}

function Printout({ blocks, numbers }: { blocks: Block[]; numbers: Record<string, Numbered> }) {
    const lines = flatten(blocks).map((block) => {
        const number = numbers[block.id];
        const indent = '    '.repeat(Math.max(0, (number?.depth ?? 1) - 1));
        if (block.kind === 'table') {
            return plain(block.content, numbers)
                .split('\n')
                .map((row) => indent + row)
                .join('\n');
        }
        const heading = block.heading ? `${titled(block.heading)} ` : '';
        return `${indent}${number?.label ? `${number.label} ` : ''}${heading}${plain(block.content, numbers)}`.trimEnd();
    });

    return (
        <Card title="Printout: what is hashed and signed">
            <pre className="overflow-x-auto font-serif text-sm leading-relaxed whitespace-pre-wrap">
                {lines.join('\n')}
            </pre>
            <p className="mt-3 text-xs text-ink-3">
                References become plain words and defined terms are just capitalized words. Nothing is clickable on
                paper.
            </p>
        </Card>
    );
}

// (ai) Tree helpers. Every operation returns a new tree and carries the block's whole subtree with it.

/** (ai) The tree as a string that ignores how it was written (absent vs null heading, key order). */
export function canonical(blocks: Block[]): string {
    const tidy = (list: Block[]): unknown[] =>
        list.map((block) => [
            block.id,
            block.kind,
            block.heading ?? null,
            block.content.map((span) => (span.type === 'ref' ? ['ref', span.target] : ['text', span.text])),
            tidy(block.children ?? []),
            block.amends ? [block.amends.target, block.amends.effect] : null,
        ]);
    return JSON.stringify(tidy(blocks));
}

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
/**
 * (ai) The terms defined on screen and the clause defining each: the server's list (every way of defining one, as the
 * Defined terms panel shows), plus a `"Term" means` just typed that it hasn't seen yet.
 */
function definedTerms(blocks: Block[], known: { term: string; section_id: string }[] = []) {
    const terms: Record<string, Block> = {};
    const all = flatten(blocks);
    const words = (block: Block) => block.content.map((span) => (span.type === 'text' ? span.text : '')).join('');
    for (const { term, section_id } of known) {
        const block = all.find((each) => each.id === section_id);
        if (block && words(block).includes(term)) terms[term] = block;
    }
    for (const block of all) {
        const match = /^["“]([^"”]+)["”] means/.exec(words(block));
        if (match) terms[match[1]] ??= block;
    }
    return terms;
}

function restructure(blocks: Block[], id: string, move: Move): Block[] | null {
    if (move === 'indent') return indent(blocks, id);
    if (move === 'outdent') return outdent(blocks, id);
    return shift(blocks, id, move === 'up' ? -1 : 1);
}

function escape(text: string) {
    return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

/** (ai) Finds the list that holds `id`, so siblings can be reordered; null when absent. */
/** (ai) Where a section sits in the tree, for putting back typing in a clause that was never saved. */
function placeOf(blocks: Block[], id: string): Place | undefined {
    const found = locate(blocks, id);
    if (!found) return undefined;
    return {
        parent: parentOf(blocks, id)?.id ?? null,
        after: found.index > 0 ? found.list[found.index - 1].id : null,
    };
}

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

/**
 * (ai) Turns a click on a clause's reading view into the editor position under the mouse. Each content span is
 * marked `data-span`; text counts one per character and a reference counts as one. A click on the heading opens
 * the heading; one on the number starts at the beginning of the text; anything that can't be placed goes to the end.
 */
function clickedPosition(event: { clientX: number; clientY: number }, content: Span[]): Start {
    const caret = caretFromPoint(event.clientX, event.clientY);
    if (!caret) return 'end';
    const element = caret.node instanceof Element ? caret.node : caret.node.parentElement;
    if (element?.closest('[data-heading]')) return 'heading';
    const host = element?.closest<HTMLElement>('[data-span]');
    if (!host) return 1;

    const index = Number(host.dataset.span);
    const range = document.createRange();
    range.setStart(host, 0);
    range.setEnd(caret.node, caret.offset);
    const within = content[index]?.type === 'ref' ? 0 : range.toString().length;
    const before = content.slice(0, index).reduce((sum, span) => sum + (span.type === 'ref' ? 1 : span.text.length), 0);
    return 1 + before + within;
}

type CaretDocument = Document & {
    caretPositionFromPoint?: (x: number, y: number) => { offsetNode: Node; offset: number } | null;
    caretRangeFromPoint?: (x: number, y: number) => Range | null;
};

function caretFromPoint(x: number, y: number): { node: Node; offset: number } | null {
    const page = document as CaretDocument;
    const standard = page.caretPositionFromPoint?.(x, y);
    if (standard) return { node: standard.offsetNode, offset: standard.offset };
    const webkit = page.caretRangeFromPoint?.(x, y);
    return webkit ? { node: webkit.startContainer, offset: webkit.startOffset } : null;
}

type DropTarget = { id: string; where: 'before' | 'after' | 'inside' };
type Where = 'after' | 'first-child' | 'last-child';

interface Clauses {
    isNew: (id: string) => boolean;
    /** (ai) Adds an empty clause (after `anchor`, or inside it; at the end of the agreement when null) and opens it. */
    add: (anchor: string | null, where: Where, kind?: 'clause' | 'table') => void;
    /** (ai) Removes a clause that was added and never given text; false when `id` is not such a clause. */
    discard: (id: string) => boolean;
    split: (id: string, head: Span[], tail: Span[], heading: string | null) => void;
    paste: (id: string, head: Span[], tail: Span[], heading: string | null, pasted: Pasted[]) => void;
    join: (id: string, content: Span[]) => void;
    removeEmpty: (id: string) => void;
}

type Pasted = { level: number; heading: string | null; content: Span[] };

type Act = (
    update: Block[] | null | ((current: Block[]) => Block[] | null),
    message: string,
    moved?: string,
    kind?: string,
) => void;

/** (ai) One version of one section. The history is append-only: undo and restore add versions, never remove them. */
interface Revision {
    version: number;
    content: Span[];
    heading: string | null | undefined;
    author: string;
    at: number;
    what: string;
}

function seedHistory(blocks: Block[]): Record<string, Revision[]> {
    const at = Date.now();
    return Object.fromEntries(
        flatten(blocks).map((block) => [
            block.id,
            [
                {
                    version: 1,
                    content: block.content,
                    heading: block.heading,
                    author: 'Sample agreement',
                    at,
                    what: 'Imported',
                },
            ],
        ]),
    );
}

/** (ai) Adds a version to every section the change touched: text edited, created, or (for `moved`) moved. */
function stamp(
    history: Record<string, Revision[]>,
    previous: Block[],
    next: Block[],
    author: string,
    kind: string | undefined,
    moved: string | undefined,
): Record<string, Revision[]> {
    const before = new Map(flatten(previous).map((block) => [block.id, block]));
    const was = numberAll(previous);
    const now = numberAll(next);
    const out = { ...history };

    for (const block of flatten(next)) {
        const old = before.get(block.id);
        const list = out[block.id] ?? [];
        const edited =
            old && (JSON.stringify(old.content) !== JSON.stringify(block.content) || old.heading !== block.heading);
        const relocated = block.id === moved && was[block.id]?.reference !== now[block.id]?.reference;
        let what: string | null = null;
        if (!old) what = kind ?? 'Created';
        else if (edited) {
            const words = changedWords(plain(old.content, was), plain(block.content, was));
            what = kind ?? `Edited (${words} word${words === 1 ? '' : 's'} changed)`;
        } else if (relocated) {
            what =
                kind ??
                `Moved from ${was[block.id]?.reference ?? 'elsewhere'} to ${now[block.id]?.reference ?? 'elsewhere'}`;
        }
        if (what) {
            out[block.id] = [
                ...list,
                {
                    version: list.length + 1,
                    content: block.content,
                    heading: block.heading,
                    author,
                    at: Date.now(),
                    what,
                },
            ];
        }
    }
    return out;
}

function restoreTo(
    blocks: Block[],
    id: string,
    revision: { content: Span[] | null; heading: string | null | undefined },
): Block[] | null {
    const tree = structuredClone(blocks);
    const at = locate(tree, id);
    if (!at) return null;
    if (!revision.content) return null;
    at.list[at.index].content = structuredClone(revision.content);
    at.list[at.index].heading = revision.heading;
    return tree;
}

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

function newId() {
    return `clause-${Math.random().toString(36).slice(2, 8)}`;
}

/**
 * (ai) Where "Add a clause" goes: after the last top-level clause when plain paragraphs follow it (a signature block
 * closing the contract), so the new clause doesn't land below the signatures. Null means the very end.
 */
function lastClauseBeforeClosing(blocks: Block[]): string | null {
    const last = blocks.map((block) => block.kind).lastIndexOf('clause');
    return last >= 0 && last < blocks.length - 1 ? blocks[last].id : null;
}

function insert(blocks: Block[], anchor: string | null, where: Where, block: Block): Block[] | null {
    const tree = structuredClone(blocks);
    if (anchor === null) return [...tree, block];
    const at = locate(tree, anchor);
    if (!at) return null;
    const target = at.list[at.index];
    if (where === 'after') at.list.splice(at.index + 1, 0, block);
    else if (where === 'first-child') target.children.unshift(block);
    else target.children.push(block);
    return tree;
}

function remove(blocks: Block[], id: string): Block[] | null {
    const tree = structuredClone(blocks);
    const at = locate(tree, id);
    if (!at) return null;
    at.list.splice(at.index, 1);
    return tree;
}

/** (ai) `heading`: a string sets it, null removes it, undefined leaves it as it is. */
function replaceContent(blocks: Block[], id: string, content: Span[], heading?: string | null): Block[] | null {
    const tree = structuredClone(blocks);
    const at = locate(tree, id);
    if (!at) return null;
    const block = at.list[at.index];
    block.content = content;
    if (heading === null) delete block.heading;
    else if (heading !== undefined) block.heading = heading;
    return tree;
}

/** (ai) The note and version summary for saving a clause: "Added …", "Retitled … “Notices”", or "Edited …". */
function describeEdit(blocks: Block[], id: string, content: Span[], heading: string | null, fresh: boolean): string {
    const name = numberAll(blocks)[id]?.reference ?? 'the section';
    if (fresh) return `Added ${name}.`;
    const at = locate(blocks, id);
    const block = at?.list[at.index];
    if (!block) return `Edited ${name}.`;
    const before = block.heading ?? null;
    const textChanged = JSON.stringify(block.content) !== JSON.stringify(content);
    if (before === heading || textChanged) return `Edited ${name}.`;
    if (!heading) return `Removed the heading of ${name}.`;
    // (ai) A heading with quotation marks of its own gets single ones inside ours.
    const quoted = `“${heading.replace(/[“"](?=\S)/g, '‘').replace(/[”"]/g, '’')}”`;
    return before ? `Retitled ${name} ${quoted}.` : `Added the heading ${quoted} to ${name}.`;
}
