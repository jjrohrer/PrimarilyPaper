import { Extension, Node, type JSONContent } from '@tiptap/core';
import Document from '@tiptap/extension-document';
import Paragraph from '@tiptap/extension-paragraph';
import Text from '@tiptap/extension-text';
import { UndoRedo } from '@tiptap/extensions';
import { Plugin } from '@tiptap/pm/state';
import { Decoration, DecorationSet, type EditorView } from '@tiptap/pm/view';
import { EditorContent, NodeViewWrapper, ReactNodeViewRenderer, useEditor, type NodeViewProps } from '@tiptap/react';
import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';

/**
 * (ai) Edits one clause in place, the way Notion does: the text stays where it is, with a faint tint, references stay
 * as links that move as one unit (kept by block id) and defined terms stay styled. `@` or `{{` opens a section picker that filters as you
 * type. Click away saves (flashing Save so it's clear what happened); Esc closes when nothing changed, and twice
 * (flashing Cancel) discards when something did. The Save / Cancel bar floats under the clause, so opening a clause
 * never shifts the page.
 * Enter starts a new clause, splitting this one at the cursor; ⌘Enter saves and closes. Backspace in an empty clause
 * removes it. ⌘Z undoes typing inside the clause. Tab is left alone so it moves focus, like any form.
 */

export type Span = { type: 'text'; text: string } | { type: 'ref'; target: string };
export type Move = 'indent' | 'outdent' | 'up' | 'down';
export interface PickableSection {
    id: string;
    reference: string;
    summary: string;
}

interface Props {
    /** (ai) Shown inline before the text, e.g. the clause number and heading, so editing doesn't shift anything. */
    lead?: ReactNode;
    spans: Span[];
    /** (ai) Where the cursor starts: an editor position (from where the person clicked) or the end. */
    startAt?: number | 'end';
    label: (blockId: string) => string;
    sections: PickableSection[];
    terms: string[];
    onSave: (spans: Span[]) => void;
    onCancel: (discarded: number) => void;
    onRestructure: (move: Move, spans: Span[]) => void;
    /** (ai) ↑ on the first line or ↓ on the last: save and move into the previous or next section. */
    onLeave?: (direction: 'up' | 'down', spans: Span[]) => void;
    /** (ai) Enter: the text before the cursor stays, the text after it starts a new clause (empty at the end). */
    onSplit?: (before: Span[], after: Span[]) => void;
    /** (ai) Backspace in an empty clause. */
    onRemoveEmpty?: () => void;
}

const TINT = 'rgb(255 252 240)';
// (ai) References look the same while editing as when reading (a link), and act as one unit: selecting one tints it.
const CHIP =
    'rounded-sm font-semibold whitespace-nowrap text-indigo-700 underline decoration-indigo-300 underline-offset-2 select-none';
const TERM =
    'font-medium text-indigo-600 underline decoration-dotted decoration-indigo-400 decoration-1 underline-offset-4';

export function ClauseEditor({
    lead,
    spans,
    startAt = 'end',
    label,
    sections,
    terms,
    onSave,
    onCancel,
    onRestructure,
    onLeave,
    onSplit,
    onRemoveEmpty,
}: Props) {
    const [original] = useState(() => plain(spans, label));
    const [now, setNow] = useState(original);
    const [query, setQuery] = useState<{ trigger: string; text: string } | null>(null);
    const [active, setActive] = useState(0);
    const [armed, setArmed] = useState(false);
    const finished = useRef(false);
    const disarm = useRef<number | undefined>(undefined);
    const cancelLink = useRef<HTMLButtonElement>(null);
    const saveLink = useRef<HTMLButtonElement>(null);
    // (ai) TipTap keeps the callbacks from the first render, so they reach the parent through this ref.
    const handlers = useRef({ onSave, onCancel, onRestructure, onLeave, onSplit, onRemoveEmpty });
    handlers.current = { onSave, onCancel, onRestructure, onLeave, onSplit, onRemoveEmpty };
    const box = useRef<HTMLDivElement>(null);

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
    const live = useRef({ query, matches, active, changes, armed });
    live.current = { query, matches, active, changes, armed };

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
        autofocus: startAt,
        editorProps: {
            attributes: { class: 'outline-none', 'aria-label': 'Clause text' },
            handleKeyDown: (view, event) => keyDown(event, view),
            handlePaste: (view, event) => {
                const text = event.clipboardData?.getData('text/plain');
                if (!text) return false;
                const nodes = toDoc(fromText(text, sections)).content?.[0]?.content ?? [];
                editor?.chain().focus().insertContent(nodes).run();
                view.focus();
                return true;
            },
        },
        onUpdate: ({ editor }) => {
            setNow(plain(fromDoc(editor.getJSON()), label));
            detectQuery();
        },
        onSelectionUpdate: () => detectQuery(),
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

    function save({ flash = false }: { flash?: boolean } = {}) {
        if (finished.current) return;
        finished.current = true;
        const spans = current();
        if (!flash) return handlers.current.onSave(spans);
        flashLink(saveLink.current, 'rgb(220 252 231)', 'rgb(74 222 128)');
        window.setTimeout(() => handlers.current.onSave(spans), 320);
    }

    function cancel() {
        if (finished.current) return;
        finished.current = true;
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
        const from = to - open.trigger.length - open.text.length;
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
            );
            return true;
        }
        if (event.key === 'Backspace' && empty && handlers.current.onRemoveEmpty) {
            finished.current = true;
            handlers.current.onRemoveEmpty();
            return true;
        }
        const leaving = event.key === 'ArrowUp' ? 'up' : event.key === 'ArrowDown' ? 'down' : null;
        const plainArrow = !event.shiftKey && !event.metaKey && !event.ctrlKey && !event.altKey;
        if (leaving && plainArrow && handlers.current.onLeave && view.endOfTextblock(leaving)) {
            finished.current = true;
            handlers.current.onLeave(leaving, current());
            return true;
        }
        const move = shortcut(event);
        if (move) {
            finished.current = true;
            handlers.current.onRestructure(move, current());
            return true;
        }
        return false;
    }

    // (ai) Esc works wherever focus is while a clause is open.
    useEffect(() => {
        const onKey = (event: KeyboardEvent) => {
            if (event.key !== 'Escape') return;
            event.preventDefault();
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
            <span
                className="rounded-sm [&_.ProseMirror]:inline [&_.ProseMirror_p]:inline"
                style={{ backgroundColor: TINT, boxShadow: `0 0 0 4px ${TINT}` }}
            >
                <EditorContent editor={editor} className="inline" />
            </span>

            {query && (
                <div className="absolute top-full left-0 z-20 mt-8 max-h-56 w-[28rem] max-w-full overflow-y-auto rounded-md border border-stone-300 bg-white text-sm shadow-lg">
                    <p className="px-3 py-1 text-xs text-stone-500">
                        Reference a section{query.text ? ` matching “${query.text}”` : ''} · ↑↓ and Enter
                    </p>
                    {matches.length === 0 && <p className="px-3 py-1.5 text-stone-500">No section matches.</p>}
                    {matches.map((section, index) => (
                        <button
                            key={section.id}
                            type="button"
                            onMouseDown={keepFocus}
                            onClick={() => pick(section)}
                            className={`block w-full truncate px-3 py-1.5 text-left ${index === active ? 'bg-stone-100' : 'hover:bg-stone-50'}`}
                        >
                            <span className="font-medium">{section.reference}</span>{' '}
                            <span className="text-stone-500">{section.summary}</span>
                        </button>
                    ))}
                </div>
            )}

            {/* (ai) A small floating bar under the clause: it never pushes the page down. */}
            <div className="absolute top-full right-0 z-10 mt-1 flex items-center gap-3 rounded-md bg-white/95 px-2 py-0.5 text-xs text-stone-400 shadow-sm ring-1 ring-stone-200">
                <span aria-live="polite">
                    {armed
                        ? 'Press Esc again to cancel'
                        : onSplit
                          ? 'Enter adds a clause · ⌘Enter or click away saves'
                          : 'Click away or Enter saves'}
                </span>
                {changes > 0 && (
                    <span className="tabular-nums">
                        {changes === 1 ? '1 word changed' : `${changes} words changed`}
                    </span>
                )}
                <button
                    ref={saveLink}
                    type="button"
                    onMouseDown={keepFocus}
                    onClick={() => save()}
                    className="rounded px-1 font-medium text-stone-600 hover:text-stone-900"
                >
                    Save
                </button>
                <button
                    ref={cancelLink}
                    type="button"
                    onMouseDown={keepFocus}
                    onClick={cancel}
                    className="rounded px-1 text-stone-500 hover:text-stone-900"
                >
                    Cancel
                </button>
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
            <span contentEditable={false} className={`${CHIP} ${selected ? 'bg-indigo-100' : ''}`}>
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
        const names = [...this.options.terms].sort((a, b) => b.length - a.length);
        if (names.length === 0) return [];
        const pattern = new RegExp(`(?<!")\\b(${names.map(escapeRegex).join('|')})\\b(?!")`, 'g');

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
function fromText(text: string, sections: PickableSection[]): Span[] {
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
}

/** (ai) Word-level differences, removed words before added ones (as `documents::diff` does on the server). */
export function diffWords(before: string, after: string): WordChange[] {
    const a = before.split(/\s+/).filter(Boolean);
    const b = after.split(/\s+/).filter(Boolean);
    const longest = lcsTable(a, b);
    const out: WordChange[] = [];
    const push = (change: WordChange['change'], word: string) => {
        const last = out[out.length - 1];
        if (last?.change === change) last.text += ` ${word}`;
        else out.push({ change, text: word });
    };
    let i = 0;
    let j = 0;
    while (i < a.length || j < b.length) {
        if (i < a.length && j < b.length && a[i] === b[j]) push('same', (j++, a[i++]));
        else if (i < a.length && (j === b.length || longest[i + 1][j] >= longest[i][j + 1])) push('removed', a[i++]);
        else push('added', b[j++]);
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
