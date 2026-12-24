import { Extension, Node, type JSONContent } from '@tiptap/core';
import Document from '@tiptap/extension-document';
import Paragraph from '@tiptap/extension-paragraph';
import Text from '@tiptap/extension-text';
import { UndoRedo } from '@tiptap/extensions';
import { Plugin } from '@tiptap/pm/state';
import { Decoration, DecorationSet, type EditorView } from '@tiptap/pm/view';
import { EditorContent, NodeViewWrapper, ReactNodeViewRenderer, useEditor, type NodeViewProps } from '@tiptap/react';
import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { MenuItem, titled, ToolButton } from '../ui';
import { releaseKeys } from './keyBuffer';
import { pastedClauses } from './pasteClauses';
import { useKeeper } from './workingCopy';

/**
 * (ai) Edits one clause in place, the way Notion does: the text stays where it is, with a faint tint, references stay
 * as links that move as one unit (kept by block id) and defined terms stay styled. `@` or `{{` opens a section picker that filters as you
 * type. Click away saves (flashing Save so it's clear what happened); Esc closes when nothing changed, and twice
 * (flashing Cancel) discards when something did. The Save / Cancel bar floats under the clause, so opening a clause
 * never shifts the page.
 * Enter starts a new clause, splitting this one at the cursor; ⌘Enter saves and closes. Backspace in an empty clause
 * removes it. ⌘Z undoes typing inside the clause.
 * The heading ("Term.") is edited in place too, as plain bold text before the clause text; the full stop after it is
 * printed, not typed. "Add heading" in the bar (reachable with Tab) adds one; ←/↑ at the start of the text and →/↓/Enter
 * at the end of the heading move between them, and Backspace in an empty heading removes it. Tab is left alone so it moves focus, like any form.
 */

export type Span = { type: 'text'; text: string } | { type: 'ref'; target: string };

/**
 * (ai) Dispatched on `document` to save whatever clause is open, at once (no Save flash): the page sends it before
 * leaving for Publish, so an open clause's words are in the draft and not lost when the page changes.
 */
export const COMMIT_OPEN = 'editor:commit-open';
export type Move = 'indent' | 'outdent' | 'up' | 'down';
/** (ai) Where the cursor starts: an editor position, the end of the text, or the heading. */
export type Start = number | 'end' | 'heading';
export interface PickableSection {
    id: string;
    reference: string;
    summary: string;
}

interface Props {
    /** (ai) The block being edited, so typing can be kept as it happens (see `workingCopy`). */
    blockId?: string;
    /** (ai) Shown inline before the heading and text, e.g. the clause number, so editing doesn't shift anything. */
    lead?: ReactNode;
    spans: Span[];
    /** (ai) The clause's heading; undefined when the block can't have one (the title, paragraphs). */
    heading?: string | null;
    startAt?: Start;
    label: (blockId: string) => string;
    sections: PickableSection[];
    terms: string[];
    /** (ai) Every way out that keeps the edit passes the heading as well: null when there is none. */
    onSave: (spans: Span[], heading: string | null) => void;
    onCancel: (discarded: number) => void;
    /** (ai) `at`: where the caret was, so the clause reopens there after the move. */
    onRestructure: (move: Move, spans: Span[], heading: string | null, at?: number) => void;
    /** (ai) ↑ on the first line or ↓ on the last: save and move into the previous or next section. */
    onLeave?: (direction: 'up' | 'down', spans: Span[], heading: string | null) => void;
    /** (ai) Enter: the text before the cursor stays, the text after it starts a new clause (empty at the end). */
    onSplit?: (before: Span[], after: Span[], heading: string | null) => void;
    /** (ai) Whether Shift+Tab in the first word can outdent (the clause is a sub-clause); else Shift+Tab moves focus. */
    canOutdent?: boolean;
    /** (ai) A paste of several paragraphs: the text before the caret, after it, the heading, and the new clauses. */
    onPasteClauses?: (
        before: Span[],
        after: Span[],
        heading: string | null,
        pasted: { level: number; heading: string | null; content: Span[] }[],
    ) => void;
    /** (ai) Backspace in an empty clause. */
    onRemoveEmpty?: () => void;
    /** (ai) Backspace at the very start of a clause with text: join it to the clause before (ED-11). */
    onJoinPrevious?: (content: Span[]) => void;
}

const TINT = 'rgb(255 252 240)';
// (ai) References look the same while editing as when reading (a link), and act as one unit: selecting one tints it.
const CHIP =
    'rounded-sm font-semibold whitespace-nowrap text-accent underline decoration-accent-line underline-offset-2 select-none';
const TERM = 'font-medium text-accent underline decoration-dotted decoration-accent decoration-1 underline-offset-4';

export function ClauseEditor({
    blockId,
    lead,
    spans,
    heading,
    startAt = 'end',
    label,
    sections,
    terms,
    onSave,
    onCancel,
    onRestructure,
    onLeave,
    onSplit,
    onPasteClauses,
    onJoinPrevious,
    canOutdent = false,
    onRemoveEmpty,
}: Props) {
    const canHead = heading !== undefined;
    const [original] = useState(() => withHeading(heading, plain(spans, label)));
    const [body, setBody] = useState(() => plain(spans, label));
    // (ai) The heading field is uncontrolled (typing into a controlled contentEditable moves the caret); this mirrors it.
    const [title, setTitle] = useState(heading ?? '');
    const [titled, setTitled] = useState(Boolean(heading) || startAt === 'heading');
    const headingField = useRef<HTMLSpanElement>(null);
    const now = withHeading(titled ? title : null, body);
    const [query, setQuery] = useState<{ trigger: string; text: string } | null>(null);
    const [active, setActive] = useState(0);
    const [armed, setArmed] = useState(false);
    const finished = useRef(false);
    const disarm = useRef<number | undefined>(undefined);
    const cancelLink = useRef<HTMLButtonElement>(null);
    const saveLink = useRef<HTMLButtonElement>(null);
    // (ai) TipTap keeps the callbacks from the first render, so they reach the parent through this ref.
    const released = useRef(false);
    const canOutdentRef = useRef(canOutdent);
    canOutdentRef.current = canOutdent;
    const handlers = useRef({
        onSave,
        onCancel,
        onRestructure,
        onLeave,
        onSplit,
        onRemoveEmpty,
        onPasteClauses,
        onJoinPrevious,
    });
    handlers.current = {
        onSave,
        onCancel,
        onRestructure,
        onLeave,
        onSplit,
        onRemoveEmpty,
        onPasteClauses,
        onJoinPrevious,
    };
    const box = useRef<HTMLDivElement>(null);
    // (ai) Typing is kept as it happens, so a closed tab doesn't lose it; leaving the editor any way stops that (its
    // own save, a split, a move) and the committed draft takes over. TipTap keeps the first render's callbacks, so
    // these go through refs.
    const keeper = useKeeper();
    const keeperRef = useRef(keeper);
    keeperRef.current = keeper;
    const blockRef = useRef(blockId);
    blockRef.current = blockId;
    function keepTyping(content: Span[]) {
        if (!blockRef.current) return;
        keeperRef.current.report(blockRef.current, {
            content,
            has_heading: canHead,
            heading: currentHeading(),
        });
    }
    useEffect(() => {
        // (ai) An editor for a section that doesn't exist yet still counts as open.
        keeperRef.current.open(blockRef.current ?? '');
        return () => {
            keeperRef.current.done(false);
            keeperRef.current.open(null);
        };
    }, []);
    const saveNow = useRef(() => {});
    saveNow.current = () => save();
    useEffect(() => {
        const onCommit = () => saveNow.current();
        document.addEventListener(COMMIT_OPEN, onCommit);
        return () => document.removeEventListener(COMMIT_OPEN, onCommit);
    }, []);

    const matches = useMemo(() => {
        if (!query) return [];
        const needle = query.text.toLowerCase();
        return sections.filter(
            (section) =>
                section.reference.toLowerCase().replace('section ', '').startsWith(needle) ||
                section.summary.toLowerCase().includes(needle),
        );
    }, [query, sections]);
    const changes = changedWords(original, now);

    // (ai) Handlers read the latest state through this ref, because TipTap keeps the first closures it is given.
    const live = useRef({ query, matches, active, changes, armed, titled });
    live.current = { query, matches, active, changes, armed, titled };

    const editor = useEditor({
        immediatelyRender: true,
        extensions: [
            Document,
            Paragraph,
            Text,
            UndoRedo,
            SectionRefNode.configure({ label }),
            DefinedTermsHighlight.configure({ terms }),
        ],
        content: toDoc(spans),
        autofocus: startAt === 'heading' ? false : startAt,
        editorProps: {
            // (ai) The way out, read when the clause opens (VoiceOver skips the bar's hint until it changes; A11Y-48).
            attributes: {
                class: 'outline-none',
                'aria-label': 'Clause text',
                ...(onSplit ? { 'aria-description': 'Tab in the first word indents. Esc, then Tab, to leave.' } : {}),
            },
            handleKeyDown: (view, event) => keyDown(event, view),
            handlePaste: (view, event) => {
                // (ai) Several paragraphs (plain text, or a numbered list from Word) become several clauses (ED-9/10).
                const many = event.clipboardData && pastedClauses(event.clipboardData);
                if (many && handlers.current.onPasteClauses) {
                    const { doc, selection } = view.state;
                    finished.current = true;
                    keeperRef.current.done(false);
                    handlers.current.onPasteClauses(
                        trimEdge(fromDoc(doc.cut(0, selection.from).toJSON()), 'end'),
                        trimEdge(fromDoc(doc.cut(selection.to).toJSON()), 'start'),
                        currentHeading(),
                        many.map((each) => ({
                            level: each.level,
                            heading: each.heading,
                            content: fromText(each.text, sections),
                        })),
                    );
                    return true;
                }
                const text = event.clipboardData?.getData('text/plain');
                if (!text) return false;
                const nodes = toDoc(fromText(text, sections)).content?.[0]?.content ?? [];
                editor?.chain().focus().insertContent(nodes).run();
                view.focus();
                return true;
            },
        },
        onUpdate: ({ editor }) => {
            setBody(plain(fromDoc(editor.getJSON()), label));
            detectQuery();
            keepTyping(fromDoc(editor.getJSON()));
        },
        onSelectionUpdate: () => detectQuery(),
        // (ai) Keys pressed while the clause was opening are applied now, where the click put the cursor (ED-3/4).
        onFocus: ({ editor }) => {
            const keys = releaseKeys();
            if (keys.length === 0) return;
            for (const key of keys) {
                const { from, empty } = editor.state.selection;
                if (key.kind === 'all') editor.commands.selectAll();
                // (ai) Raw text, so a held leading space isn't trimmed the way parsed content would be.
                else if (key.kind === 'text') editor.view.dispatch(editor.state.tr.insertText(key.text));
                else if (!empty) editor.commands.deleteSelection();
                else if (from > 1) editor.commands.deleteRange({ from: from - 1, to: from });
            }
        },
        onBlur: ({ event }) => {
            if (finished.current) return;
            if (box.current && event.relatedTarget instanceof window.Node && box.current.contains(event.relatedTarget))
                return;
            save({ flash: true });
        },
    });

    function current() {
        return editor ? fromDoc(editor.getJSON()) : spans;
    }

    /** (ai) The heading as it will be stored: trimmed, without a typed full stop, null when empty or removed. */
    function currentHeading(): string | null {
        if (!canHead || !live.current.titled) return null;
        const text = (headingField.current?.textContent ?? '').replace(/\s+/g, ' ').trim().replace(/\.+$/, '').trim();
        return text || null;
    }

    function save({ flash = false }: { flash?: boolean } = {}) {
        if (finished.current) return;
        finished.current = true;
        keeperRef.current.done(false);
        const spans = current();
        const heading = currentHeading();
        if (!flash) return handlers.current.onSave(spans, heading);
        flashLink(saveLink.current, 'rgb(220 252 231)', 'rgb(74 222 128)');
        window.setTimeout(() => handlers.current.onSave(spans, heading), 320);
    }

    function focusHeading(at: 'start' | 'end' = 'end') {
        const field = headingField.current;
        if (!field) return;
        field.focus();
        const range = document.createRange();
        range.selectNodeContents(field);
        range.collapse(at === 'start');
        const selection = window.getSelection();
        selection?.removeAllRanges();
        selection?.addRange(range);
    }

    // (ai) Synchronous on purpose: TipTap's focus() waits a frame, and keys typed meanwhile would land in the heading.
    function focusText() {
        if (!editor) return;
        editor.commands.setTextSelection(1);
        editor.view.focus();
    }

    function addHeading() {
        setTitled(true);
        window.setTimeout(() => focusHeading('end'), 0);
    }

    // (ai) Opening on the heading (it was clicked, or "Add heading" was chosen) puts the cursor at its end.
    useEffect(() => {
        if (startAt !== 'heading') return;
        focusHeading('end');
        for (const key of releaseKeys()) {
            if (key.kind === 'text') document.execCommand('insertText', false, key.text);
        }
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    function cancel() {
        if (finished.current) return;
        finished.current = true;
        keeperRef.current.done(true);
        handlers.current.onCancel(live.current.changes);
    }

    function detectQuery() {
        if (!editor) return;
        const { $from } = editor.state.selection;
        const before = $from.parent.textBetween(0, $from.parentOffset, undefined, '￼');
        const match = /(@|\{\{)([\w.()]*)$/.exec(before);
        setQuery(match ? { trigger: match[1], text: match[2] } : null);
        setActive(0);
    }

    function pick(section: PickableSection) {
        const open = live.current.query;
        if (!editor || !open) return;
        const to = editor.state.selection.from;
        let from = to - open.trigger.length - open.text.length;
        // (ai) "Section @" → the link already reads "Section 3", so the typed word goes with it (ED-14).
        const { $from } = editor.state.selection;
        const typed = $from.parent.textBetween(0, $from.parentOffset - (to - from), undefined, '\ufffc');
        const word = /(?:^|\s)((?:section|clause)s?\s+)$/i.exec(typed)?.[1];
        if (word) from -= word.length;
        editor
            .chain()
            .focus()
            .deleteRange({ from, to })
            .insertContent({ type: 'sectionRef', attrs: { target: section.id } })
            .run();
        setQuery(null);
    }

    function flashLink(link: HTMLElement | null, background: string, ring: string) {
        link?.animate?.(
            [
                { backgroundColor: background, boxShadow: `0 0 0 3px ${ring}` },
                { backgroundColor: 'transparent', boxShadow: '0 0 0 0 transparent' },
            ],
            { duration: 700, easing: 'ease-out' },
        );
    }

    function flashCancel() {
        flashLink(cancelLink.current, 'rgb(254 226 226)', 'rgb(248 113 113)');
    }

    function escape() {
        const state = live.current;
        if (state.query) return setQuery(null);
        if (state.changes === 0) return cancel();
        flashCancel();
        if (state.armed) {
            window.clearTimeout(disarm.current);
            finished.current = true;
            window.setTimeout(() => handlers.current.onCancel(state.changes), 180);
            return;
        }
        setArmed(true);
        disarm.current = window.setTimeout(() => setArmed(false), 2000);
    }

    function keyDown(event: KeyboardEvent, view: EditorView): boolean {
        const state = live.current;
        // (ai) Tab before the first space of a clause indents it, Shift+Tab outdents a sub-clause, as in Notion (ED-7,
        // ED-20). After the first space, or right after Esc, Tab moves focus on as usual, so there's always a way out
        // (accessibility review).
        const tabKey = event.key === 'Tab' && !event.metaKey && !event.ctrlKey && !event.altKey;
        if (tabKey && !released.current && handlers.current.onSplit && view.state.selection.empty) {
            const atStart = !/\s/.test(view.state.doc.textBetween(0, view.state.selection.from, '\n', '\n'));
            // (ai) Shift+Tab at the top level can't outdent: it saves and lands on this clause's options button, not
            // somewhere further back like Publish, where one more Enter would do something big (ED-7 retest).
            if (atStart && event.shiftKey && !canOutdentRef.current) {
                save();
                return true;
            }
            if (atStart && (!event.shiftKey || canOutdentRef.current)) {
                finished.current = true;
                handlers.current.onRestructure(
                    event.shiftKey ? 'outdent' : 'indent',
                    current(),
                    currentHeading(),
                    view.state.selection.from,
                );
                return true;
            }
        }
        if (event.key !== 'Escape' && !tabKey) released.current = false;
        if (state.query && state.matches.length > 0) {
            if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
                const step = event.key === 'ArrowDown' ? 1 : -1;
                setActive((index) => (index + step + state.matches.length) % state.matches.length);
                return true;
            }
            if (event.key === 'Enter') {
                pick(state.matches[Math.min(state.active, state.matches.length - 1)]);
                return true;
            }
        }
        // (ai) Read the document from the view TipTap passes in: `editor` in this first-render closure may be null.
        const doc = view.state.doc;
        const empty = doc.firstChild?.childCount === 0;
        if (event.key === 'Enter' && (event.metaKey || event.ctrlKey || !handlers.current.onSplit)) {
            save();
            return true;
        }
        if (event.key === 'Enter' && !event.shiftKey && !event.altKey) {
            // (ai) An empty clause stays put rather than leaving a trail of empty ones.
            if (empty) return true;
            const at = view.state.selection.from;
            finished.current = true;
            handlers.current.onSplit?.(
                trimEdge(fromDoc(doc.cut(0, at).toJSON()), 'end'),
                trimEdge(fromDoc(doc.cut(at).toJSON()), 'start'),
                currentHeading(),
            );
            return true;
        }
        if (event.key === 'Backspace' && empty && !state.titled && handlers.current.onRemoveEmpty) {
            finished.current = true;
            handlers.current.onRemoveEmpty();
            return true;
        }
        if (
            event.key === 'Backspace' &&
            !empty &&
            !state.titled &&
            view.state.selection.empty &&
            view.state.selection.from <= 1 &&
            handlers.current.onJoinPrevious
        ) {
            finished.current = true;
            keeperRef.current.done(false);
            handlers.current.onJoinPrevious(current());
            return true;
        }
        const leaving = event.key === 'ArrowUp' ? 'up' : event.key === 'ArrowDown' ? 'down' : null;
        const plainArrow = !event.shiftKey && !event.metaKey && !event.ctrlKey && !event.altKey;
        const atStart = view.state.selection.empty && view.state.selection.from <= 1;
        // (ai) From the start of the text, ← and ↑ go back into the heading, and Backspace joins nothing but lands there.
        if (
            state.titled &&
            plainArrow &&
            (event.key === 'ArrowLeft' || event.key === 'Backspace' || leaving === 'up') &&
            (atStart || (leaving === 'up' && view.endOfTextblock('up')))
        ) {
            focusHeading('end');
            return true;
        }
        if (leaving && plainArrow && handlers.current.onLeave && view.endOfTextblock(leaving)) {
            finished.current = true;
            handlers.current.onLeave(leaving, current(), currentHeading());
            return true;
        }
        const move = shortcut(event);
        if (move) {
            finished.current = true;
            handlers.current.onRestructure(move, current(), currentHeading(), view.state.selection.from);
            return true;
        }
        return false;
    }

    function headingKeyDown(event: React.KeyboardEvent<HTMLSpanElement>) {
        const field = event.currentTarget;
        const selection = window.getSelection();
        const offset =
            selection && selection.isCollapsed && field.contains(selection.anchorNode) ? caretOffset(field) : -1;
        const length = field.textContent?.length ?? 0;
        const plainKey = !event.shiftKey && !event.metaKey && !event.ctrlKey && !event.altKey;
        const stop = () => {
            event.preventDefault();
            event.stopPropagation();
        };
        if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) return (stop(), save());
        if (
            (event.key === 'Enter' && plainKey) ||
            (plainKey && event.key === 'ArrowDown') ||
            (plainKey && event.key === 'ArrowRight' && offset === length)
        ) {
            stop();
            return focusText();
        }
        if (plainKey && event.key === 'Backspace' && length === 0) {
            stop();
            setTitled(false);
            setTitle('');
            return focusText();
        }
        if (plainKey && event.key === 'ArrowUp' && handlers.current.onLeave) {
            stop();
            finished.current = true;
            return handlers.current.onLeave('up', current(), currentHeading());
        }
        const move = shortcut(event);
        if (move) {
            stop();
            finished.current = true;
            handlers.current.onRestructure(move, current(), currentHeading());
        }
    }

    // (ai) Esc works wherever focus is while a clause is open. It also releases Tab: the next Tab leaves the clause
    // (keeping the edit) even at its start.
    useEffect(() => {
        const onKey = (event: KeyboardEvent) => {
            if (event.key !== 'Escape') return;
            event.preventDefault();
            released.current = true;
            escape();
        };
        document.addEventListener('keydown', onKey);
        return () => document.removeEventListener('keydown', onKey);
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    // (ai) Footer links and picker items keep focus in the editor, so pressing them doesn't count as clicking away.
    const keepFocus = (event: React.MouseEvent) => event.preventDefault();

    return (
        <div ref={box} className="relative leading-relaxed">
            {lead}
            {canHead && titled && (
                <span className="mr-1 font-semibold" style={{ backgroundColor: TINT, boxShadow: `0 0 0 4px ${TINT}` }}>
                    <span
                        ref={headingField}
                        role="textbox"
                        aria-label="Heading"
                        contentEditable="plaintext-only"
                        suppressContentEditableWarning
                        data-1p-ignore="true"
                        data-lpignore="true"
                        data-bwignore="true"
                        data-placeholder="Heading"
                        onInput={(event) => {
                            setTitle(event.currentTarget.textContent ?? '');
                            keepTyping(current());
                        }}
                        onKeyDown={headingKeyDown}
                        onPaste={(event) => {
                            event.preventDefault();
                            const text = event.clipboardData.getData('text/plain').replace(/\s+/g, ' ');
                            document.execCommand('insertText', false, text);
                        }}
                        onBlur={(event) => {
                            if (finished.current) return;
                            if (
                                event.relatedTarget instanceof window.Node &&
                                box.current?.contains(event.relatedTarget)
                            )
                                return;
                            save({ flash: true });
                        }}
                        className="outline-none empty:before:font-normal empty:before:text-ink-3 empty:before:content-[attr(data-placeholder)]"
                    >
                        {heading ?? ''}
                    </span>
                    {/* (ai) A full stop typed at the end is dropped on save; until then, don't print a second one. */}
                    {/[.:?!]$/.test(title.trimEnd()) ? '' : '.'}
                </span>
            )}
            <span
                className="rounded-sm [&_.ProseMirror]:inline [&_.ProseMirror_p]:inline"
                style={{ backgroundColor: TINT, boxShadow: `0 0 0 4px ${TINT}` }}
            >
                <EditorContent editor={editor} className="inline" />
                {editor?.isEmpty && (
                    <span aria-hidden className="pointer-events-none text-ink-3">
                        Start typing. Enter adds the next clause.
                    </span>
                )}
            </span>

            {query && (
                <div className="absolute top-full left-0 z-20 mt-8 max-h-56 w-[28rem] max-w-full overflow-y-auto rounded-md border border-line bg-surface text-sm shadow-pop">
                    <p className="px-3 py-1 text-xs text-ink-3">
                        Reference a section{query.text ? ` matching “${query.text}”` : ''} · ↑↓ and Enter
                    </p>
                    {matches.length === 0 && <p className="px-3 py-1.5 text-ink-3">No section matches.</p>}
                    {matches.map((section, index) => (
                        <MenuItem
                            key={section.id}
                            active={index === active}
                            onMouseDown={keepFocus}
                            onClick={() => pick(section)}
                        >
                            <span className="font-medium">{section.reference}</span>{' '}
                            <span className="text-ink-3">{section.summary}</span>
                        </MenuItem>
                    ))}
                </div>
            )}

            {/* (ai) A small floating bar under the clause: it never pushes the page down. */}
            <div className="absolute top-full right-0 z-10 mt-1 flex items-center gap-3 rounded-md bg-surface/95 px-2 py-0.5 text-xs text-ink-3 shadow-raised ring-1 ring-line-soft">
                <span aria-live="polite">
                    {armed
                        ? 'Press Esc again to discard changes · Tab keeps them and moves on'
                        : onSplit
                          ? 'Enter adds a clause · Tab in the first word indents · Esc, then Tab, to leave'
                          : 'Click away or Enter saves'}
                </span>
                {changes > 0 && (
                    <span className="tabular-nums">
                        {changes === 1 ? '1 word changed' : `${changes} words changed`}
                    </span>
                )}
                {canHead && !titled && (
                    <ToolButton onMouseDown={keepFocus} onClick={addHeading}>
                        Add heading
                    </ToolButton>
                )}
                <ToolButton tone="strong" ref={saveLink} onMouseDown={keepFocus} onClick={() => save()}>
                    Save
                </ToolButton>
                <ToolButton ref={cancelLink} onMouseDown={keepFocus} onClick={cancel}>
                    Cancel
                </ToolButton>
            </div>
        </div>
    );
}

// (ai) A reference to another section: an inline, atomic chip that shows the section's current number.
const SectionRefNode = Node.create<{ label: (blockId: string) => string }>({
    name: 'sectionRef',
    group: 'inline',
    inline: true,
    atom: true,
    selectable: true,
    addOptions: () => ({ label: (blockId: string) => blockId }),
    addAttributes: () => ({ target: { default: null } }),
    parseHTML: () => [
        { tag: 'span[data-section-ref]', getAttrs: (el) => ({ target: el.getAttribute('data-section-ref') }) },
    ],
    renderHTML: ({ HTMLAttributes }) => ['span', { 'data-section-ref': HTMLAttributes.target }],
    addNodeView() {
        return ReactNodeViewRenderer(RefChip);
    },
});

function RefChip({ node, extension, selected }: NodeViewProps) {
    const label = (extension.options as { label: (blockId: string) => string }).label(node.attrs.target as string);

    return (
        <NodeViewWrapper as="span" className="inline">
            <span contentEditable={false} className={`${CHIP} ${selected ? 'bg-accent-soft' : ''}`}>
                {label}
            </span>
        </NodeViewWrapper>
    );
}

// (ai) Styles every use of a defined term while editing, the same way as when reading (minus the click).
const DefinedTermsHighlight = Extension.create<{ terms: string[] }>({
    name: 'definedTermsHighlight',
    addOptions: () => ({ terms: [] }),
    addProseMirrorPlugins() {
        // (ai) Singular uses of a plural term are that term too (ED-12).
        const singular = (term: string) =>
            term.endsWith('ies')
                ? `${term.slice(0, -3)}y`
                : term.endsWith('s') && !term.endsWith('ss')
                  ? term.slice(0, -1)
                  : null;
        const names = [
            ...new Set([
                ...this.options.terms,
                ...this.options.terms.map(singular).filter((each): each is string => each !== null),
            ]),
        ].sort((a, b) => b.length - a.length);
        if (names.length === 0) return [];
        const pattern = new RegExp(`(?<!["“])\\b(${names.map(escapeRegex).join('|')})\\b(?!["”])`, 'g');

        return [
            new Plugin({
                props: {
                    decorations: (state) => {
                        const decorations: Decoration[] = [];
                        state.doc.descendants((node, pos) => {
                            if (!node.isText || !node.text) return;
                            for (const match of node.text.matchAll(pattern)) {
                                const from = pos + (match.index ?? 0);
                                decorations.push(Decoration.inline(from, from + match[0].length, { class: TERM }));
                            }
                        });
                        return DecorationSet.create(state.doc, decorations);
                    },
                },
            }),
        ];
    },
});

/** (ai) Section shortcuts while editing: Cmd/Ctrl+] indent, Cmd/Ctrl+[ outdent, Cmd/Ctrl+Shift+Up/Down move. */
export function shortcut(event: { key: string; shiftKey: boolean; metaKey: boolean; ctrlKey: boolean }): Move | null {
    const command = event.metaKey || event.ctrlKey;
    if (command && !event.shiftKey && event.key === ']') return 'indent';
    if (command && !event.shiftKey && event.key === '[') return 'outdent';
    if (command && event.shiftKey && event.key === 'ArrowUp') return 'up';
    if (command && event.shiftKey && event.key === 'ArrowDown') return 'down';
    return null;
}

function toDoc(spans: Span[]): JSONContent {
    const content = spans.flatMap((span): JSONContent[] => {
        if (span.type === 'ref') return [{ type: 'sectionRef', attrs: { target: span.target } }];
        return span.text ? [{ type: 'text', text: span.text }] : [];
    });
    return { type: 'doc', content: [{ type: 'paragraph', content }] };
}

function fromDoc(doc: JSONContent): Span[] {
    const spans: Span[] = [];
    for (const node of doc.content?.[0]?.content ?? []) {
        if (node.type === 'sectionRef') spans.push({ type: 'ref', target: String(node.attrs?.target) });
        else if (node.type === 'text' && node.text) {
            const last = spans[spans.length - 1];
            if (last?.type === 'text') last.text += node.text;
            else spans.push({ type: 'text', text: node.text });
        }
    }
    return spans;
}

/** (ai) Pasted text: `{{2.1}}`, `{{Section 2.1}}` or `{{block-id}}` become chips (e.g. from "Copy link to section"). */
/**
 * (ai) A section's words as they're typed into a Change, references written {{4.2}} so `fromText` turns them back
 * into links rather than words that wouldn't follow a move.
 */
export function editableText(section: { text: string; spans?: { type: string; text?: string; label?: string }[] }) {
    if (!section.spans?.length) return section.text;
    return section.spans
        .map((span) => (span.type === 'ref' ? `{{${(span.label ?? '').replace(/^Section /, '')}}}` : (span.text ?? '')))
        .join('');
}

export function fromText(text: string, sections: PickableSection[]): Span[] {
    return text
        .replace(/\s*\n\s*/g, ' ')
        .split(/(\{\{[^}]+\}\})/)
        .filter((part) => part !== '')
        .map((part): Span => {
            const key = /^\{\{(.+)\}\}$/
                .exec(part)?.[1]
                ?.trim()
                .replace(/^Section /, '');
            const found =
                key && sections.find((section) => section.id === key || section.reference === `Section ${key}`);
            return found ? { type: 'ref', target: found.id } : { type: 'text', text: part };
        });
}

function withHeading(heading: string | null | undefined, text: string) {
    return heading ? `${titled(heading)} ${text}` : text;
}

/** (ai) The caret's character offset inside a plain-text field. */
function caretOffset(field: HTMLElement) {
    const selection = window.getSelection();
    if (!selection || selection.rangeCount === 0) return -1;
    const range = selection.getRangeAt(0).cloneRange();
    range.selectNodeContents(field);
    range.setEnd(selection.getRangeAt(0).endContainer, selection.getRangeAt(0).endOffset);
    return range.toString().length;
}

/** (ai) Drops the spaces left at the edge of a split, so neither clause starts or ends with one. */
function trimEdge(spans: Span[], edge: 'start' | 'end'): Span[] {
    const index = edge === 'start' ? 0 : spans.length - 1;
    const span = spans[index];
    if (span?.type !== 'text') return spans;
    const text = edge === 'start' ? span.text.trimStart() : span.text.trimEnd();
    const copy = [...spans];
    if (text) copy[index] = { type: 'text', text };
    else copy.splice(index, 1);
    return copy;
}

function plain(spans: Span[], label: (blockId: string) => string) {
    return spans.map((span) => (span.type === 'ref' ? label(span.target) : span.text)).join('');
}

export interface WordChange {
    change: 'same' | 'added' | 'removed';
    text: string;
    space_before?: boolean;
}

/** (ai) Word-level differences, removed words before added ones (as `documents::diff` does on the server). */
export function diffWords(before: string, after: string): WordChange[] {
    const a = tokens(before);
    const b = tokens(after);
    const longest = lcsTable(
        a.map((token) => plainQuotes(token.text)),
        b.map((token) => plainQuotes(token.text)),
    );
    const out: WordChange[] = [];
    const push = (change: WordChange['change'], token: Token) => {
        const last = out[out.length - 1];
        if (last?.change === change) last.text += `${token.spaced ? ' ' : ''}${token.text}`;
        else out.push({ change, text: token.text, space_before: token.spaced });
    };
    let i = 0;
    let j = 0;
    while (i < a.length || j < b.length) {
        if (i < a.length && j < b.length && plainQuotes(a[i].text) === plainQuotes(b[j].text)) {
            push('same', b[j]);
            i++;
            j++;
        } else if (i < a.length && (j === b.length || longest[i + 1][j] >= longest[i][j + 1])) push('removed', a[i++]);
        else push('added', b[j++]);
    }
    return out;
}

type Token = { text: string; spaced: boolean };

/** (ai) Curly and straight quotes compare as the same, as `documents::diff` does. */
function plainQuotes(text: string) {
    return text.replace(/[\u2018\u2019]/g, "'").replace(/[\u201c\u201d]/g, '"');
}

/** (ai) Words and punctuation as separate tokens, as `documents::diff` splits them on the server. */
function tokens(text: string): Token[] {
    const out: Token[] = [];
    let end = 0;
    for (const match of text.matchAll(/[\p{L}\p{N}_’'-]+|[^\s\p{L}\p{N}]/gu)) {
        out.push({ text: match[0], spaced: match.index > end || end === 0 });
        end = match.index + match[0].length;
    }
    return out;
}

function lcsTable(a: string[], b: string[]) {
    const longest = Array.from({ length: a.length + 1 }, () => Array.from({ length: b.length + 1 }, () => 0));
    for (let i = a.length - 1; i >= 0; i--) {
        for (let j = b.length - 1; j >= 0; j--) {
            longest[i][j] = a[i] === b[j] ? longest[i + 1][j + 1] + 1 : Math.max(longest[i + 1][j], longest[i][j + 1]);
        }
    }
    return longest;
}

/** (ai) How many words were added or removed between two versions of a clause (a word-level LCS diff). */
export function changedWords(before: string, after: string) {
    if (before === after) return 0;
    const a = before.split(/\s+/).filter(Boolean);
    const b = after.split(/\s+/).filter(Boolean);
    const kept = lcsTable(a, b)[0][0];
    return Math.max(1, a.length - kept + (b.length - kept));
}

function escapeRegex(text: string) {
    return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}
