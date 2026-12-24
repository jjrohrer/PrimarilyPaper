import { Link, router } from '@inertiajs/react';
import { useEffect, useMemo, useRef, useState } from 'react';

import {
    AgreementEditor,
    canonical,
    ViewToggle,
    type Block,
    type SectionRevision,
    type View,
} from '../../../editor/AgreementEditor';
import { CoverPage, withFields } from '../../../editor/CoverPage';
import { StandardAgreement } from '../../../editor/StandardAgreement';
import { TermIssues, type DefinedTerm, type TermIssue } from '../../../editor/TermIssues';
import { ExplainerCarousel } from '../../../explainers/ExplainerCarousel';
import {
    Button,
    Callout,
    Card,
    ClauseText,
    CopyBox,
    jumpTo,
    LinkButton,
    Page,
    TextButton,
    titled,
    WordDiff,
} from '../../../ui';
import { COMMIT_OPEN } from '../../../editor/ClauseEditor';
import { noteChange } from '../../../editor/undoHistory';
import { CopyModal } from '../../../editor/CopyModal';
import { AlsoEditing, OthersProvider, usePresence, whoSaved, type Elsewhere } from '../../../editor/presence';
import { OriginalNotice, type Original } from '../../../editor/OriginalNotice';
import { OriginalPane } from '../../../editor/OriginalPane';
import {
    KeeperProvider,
    takeKeptTyping,
    useWorkingCopy,
    type KeptTyping,
    type TypingState,
    type WorkingEdit,
} from '../../../editor/workingCopy';
import type { Section } from '../../../ui';

interface EditorProps {
    id: string;
    title: string;
    version_id: string;
    version: string;
    content_hash: string;
    published: string | null;
    published_changes: string[];
    blocks: Block[];
    sections: Section[];
    /** (ai) The standard terms this agreement is built on (locked), or null when written from scratch. */
    standard: string | null;
    term_issues: TermIssue[];
    defined_terms: DefinedTerm[];
}

/** (ai) Typing the person hadn't committed when the page last closed (see `workingCopy`). */
interface WorkingCopy {
    block_id: string;
    reference: string;
    base_version_id: string;
    edit: WorkingEdit;
    text: string;
    saved_at: string;
}

type SaveState =
    | { kind: 'opened'; version: string; published: string | null }
    | { kind: 'saved'; version: string }
    | { kind: 'saving' }
    | { kind: 'refused'; message: string };

/**
 * (ai) The real block editor. Each change is saved straight away as the next draft: the whole tree, the version it
 * started from, and a one-line summary. Saves go one at a time; changes made while one is in flight are combined
 * into the next. If someone else saved first, the server combines the two when they touch different sections; when
 * they changed the same one it refuses, and the editor shows the latest version with this tab's words to copy.
 */
/**
 * (ai) A fresh editor for each agreement: moving from one agreement's editor to another's (starting a copy) must not
 * carry the first one's blocks and undo history across.
 */
export default function EditPage(props: Parameters<typeof Edit>[0]) {
    return <Edit key={props.editor.id} {...props} />;
}

function Edit({
    editor,
    history,
    signed_version,
    working_copy,
    original,
    source,
}: {
    editor: EditorProps;
    /** (ai) The previous agreement this one was copied from, with the sections changed since. */
    source?: { source_id: string; source_title: string; source_version: string; changes: unknown[] } | null;
    /** (ai) The file an imported agreement was converted from. */
    original?: Original | null;
    working_copy?: WorkingCopy | null;
    history?: SectionRevision[] | null;
    /** (ai) The newest version everyone signed, if any. */
    signed_version: string | null;
}) {
    const [view, setView] = useState<View>('editor');
    // (ai) A checked conversion is the record of the old contract: shown, not edited.
    const record = Boolean(original?.checked_at);
    const [copying, setCopying] = useState(false);
    // (ai) The original file showing beside its conversion.
    const [beside, setBeside] = useState(false);
    const [state, setState] = useState<SaveState>({
        kind: 'opened',
        version: editor.version,
        published: editor.published,
    });
    const [historyFor, setHistoryFor] = useState<string | null>(null);
    // (ai) Bumped to rebuild the editor from the server's tree after a refused save.
    const [generation, setGeneration] = useState(0);
    const base = useRef(editor.version_id);
    // (ai) The tree of the version this tab last loaded or saved: what its own edits are measured against.
    const known = useRef<Block[]>(editor.blocks);
    // (ai) The server has edits from elsewhere that this tab can't show yet (a section is open here). `known` then
    // stays the tree this tab's text comes from, and goes with each save so the server can combine the two.
    const behind = useRef(false);
    const [openSection, setOpenSection] = useState<string | null>(null);
    const openRef = useRef<string | null>(null);
    // (ai) Edits from elsewhere waiting to be shown, and ones just shown.
    const [waiting, setWaiting] = useState<Elsewhere | null>(null);
    const [news, setNews] = useState<Elsewhere | null>(null);
    const pending = useRef<{ blocks: Block[]; summaries: string[] } | null>(null);
    const inFlight = useRef(false);
    // (ai) A draft save that didn't reach the server (offline, or a server error) is kept, retried, and copied to this
    // browser so a reload doesn't lose it; the status says so until it's through (editor review ED-1/2/5).
    const [offline, setOffline] = useState(false);
    const failing = useRef(false);
    const [typing, setTyping] = useState<TypingState>('idle');
    const unsavedKey = `editor-unsaved:${editor.id}`;
    const historyRef = useRef(historyFor);
    historyRef.current = historyFor;
    // (ai) The Cover Page fields are edited in their own panel; the block editor gets the rest of the tree, and each
    // save puts the two back together.
    const [fields, setFields] = useState(() => editor.blocks.filter((block) => block.kind === 'field'));
    const body = useRef(editor.blocks.filter((block) => block.kind !== 'field'));
    const fieldsRef = useRef(fields);
    // (ai) On standard terms, Changes are edited in their own part too; they sit at the end of the tree.
    const [changes, setChanges] = useState(() => editor.blocks.filter((block) => block.kind === 'change'));

    // (ai) The server's numbering of the newest saved tree, which the editor shows whenever its tree matches.
    const compiled = useMemo(
        () => ({
            blocks: editor.blocks.filter((block) => block.kind !== 'field'),
            sections: editor.sections,
            terms: editor.defined_terms,
        }),
        [editor.blocks, editor.sections, editor.defined_terms],
    );

    useEffect(() => {
        // (ai) Only for the text this tab holds (it was published, say). A version with someone else's edits becomes
        // the starting point when it's shown (`rebuild`), or the next save would undo them.
        if (!inFlight.current && !behind.current && canonical(editor.blocks) === canonical(known.current)) {
            base.current = editor.version_id;
        }
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [editor.version_id]);
    // (ai) Published from elsewhere (marking an import checked): the status line follows, not "Unpublished changes".
    useEffect(() => {
        setState((now) =>
            now.kind === 'saving' ? now : { kind: 'opened', version: editor.version, published: editor.published },
        );
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [editor.published]);

    // (ai) Starts the editor again from a tree the server saved (after a refused save, or a rename it made itself).
    const rebuild = (saved: EditorProps) => {
        const focused = document.activeElement?.id;
        known.current = saved.blocks;
        base.current = saved.version_id;
        behind.current = false;
        setWaiting(null);
        // (ai) Keyboard users keep their place: the same control in the rebuilt editor.
        if (focused) {
            window.setTimeout(() => {
                if (document.activeElement === document.body) document.getElementById(focused)?.focus();
            }, 50);
        }
        body.current = saved.blocks.filter((block) => block.kind !== 'field');
        fieldsRef.current = saved.blocks.filter((block) => block.kind === 'field');
        setFields(fieldsRef.current);
        setChanges(saved.blocks.filter((block) => block.kind === 'change'));
        setGeneration((count) => count + 1);
    };

    // (ai) "Publish…" leaves only once every edit has reached the server. The click itself commits a clause still
    // open in the editor (Esc keeps it open), so leaving at once loaded the versions page without that last change.
    const [leaving, setLeaving] = useState(false);
    // (ai) Sections whose words a refused save would have changed: shown to copy, since the screen now shows the latest.
    const [notSaved, setNotSaved] = useState<{ id: string; reference: string; text: string }[]>([]);
    const toPublish = async () => {
        setLeaving(true);
        document.dispatchEvent(new CustomEvent(COMMIT_OPEN));
        // (ai) A click-away save already under way lands after its Save flash (about a third of a second).
        await new Promise((resolve) => window.setTimeout(resolve, 400));
        const started = Date.now();
        while ((inFlight.current || pending.current) && Date.now() - started < 20000) {
            flush();
            await new Promise((resolve) => window.setTimeout(resolve, 100));
        }
        // (ai) Not through (offline, or the server refused): stay, and the status says why.
        if (inFlight.current || pending.current || failing.current) return setLeaving(false);
        router.visit(`/agreements/${editor.id}/versions`);
    };

    const flush = () => {
        if (inFlight.current || !pending.current) return;
        const { blocks, summaries } = pending.current;
        pending.current = null;
        inFlight.current = true;
        const sentFrom = base.current;
        const sent = JSON.stringify(blocks);
        const expected = canonical(blocks);
        setState({ kind: 'saving' });
        let failed = false;
        const keep = () => {
            failed = true;
            failing.current = true;
            // (ai) Newer changes made meanwhile are a whole tree too, so they win; their summaries follow these.
            pending.current = pending.current
                ? { blocks: pending.current.blocks, summaries: [...summaries, ...pending.current.summaries] }
                : { blocks, summaries };
            try {
                window.localStorage.setItem(unsavedKey, JSON.stringify({ base: sentFrom, ...pending.current }));
            } catch {
                // (ai) Storage refused: the warning on screen still says it isn't saved.
            }
            setOffline(true);
        };

        router.post(
            `/agreements/${editor.id}/drafts`,
            {
                base_version_id: sentFrom,
                blocks: sent,
                ...(behind.current ? { ancestor: JSON.stringify(known.current) } : {}),
                summary:
                    summaries.length === 1
                        ? summaries[0]
                        : `${summaries[summaries.length - 1]} (and ${summaries.length - 1} more)`,
            },
            {
                preserveScroll: true,
                preserveState: true,
                // (ai) `source` too: a copy's "N sections changed" since the previous agreement follows each save.
                only: historyRef.current
                    ? ['editor', 'history', 'source', 'original']
                    : ['editor', 'source', 'original'],
                onNetworkError: () => {
                    keep();
                    return false;
                },
                onHttpException: (response) => {
                    if (response.status < 500) return;
                    keep();
                    return false;
                },
                onSuccess: (page) => {
                    failing.current = false;
                    setOffline(false);
                    try {
                        window.localStorage.removeItem(unsavedKey);
                    } catch {
                        // (ai) Nothing to clear.
                    }
                    const saved = page.props.editor as EditorProps;
                    const combined = page.flash?.combined as { elsewhere: Elsewhere | null } | undefined;
                    if (combined) {
                        // (ai) Saved together with edits from elsewhere: show them now, or once nothing is open here.
                        known.current = blocks;
                        base.current = saved.version_id;
                        behind.current = true;
                        setState({ kind: 'saved', version: saved.version });
                        const theirs = combined.elsewhere ?? waitingRef.current;
                        if (quiet()) {
                            rebuild(saved);
                            tell(theirs);
                        } else if (theirs) setWaiting(theirs);
                        return;
                    }
                    // (ai) A refused save leaves the server's newest tree different from the one this tab sent
                    // (someone else saved first, or the tree was invalid), so compare trees, not version numbers.
                    if (saved.version_id === sentFrom || canonical(saved.blocks) !== expected) {
                        // (ai) The newest words this tab has, which the latest version replaces on screen: keep them
                        // to copy, so typing done here isn't simply lost (user test: a second tab saved first).
                        const mine = pending.current?.blocks ?? blocks;
                        pending.current = null;
                        setNotSaved(differingSections(mine, known.current, saved));
                        setState({
                            kind: 'refused',
                            message: 'Not saved: the agreement changed elsewhere. Showing the latest version.',
                        });
                        rebuild(saved);
                    } else {
                        const before = known.current;
                        known.current = saved.blocks;
                        behind.current = false;
                        setState({ kind: 'saved', version: saved.version });
                        // (ai) A recovered edit was saved behind the editors' backs: show it in them.
                        if (rebuildAfterSave.current) {
                            rebuildAfterSave.current = false;
                            noteChange(
                                editor.id,
                                before.filter((block) => block.kind !== 'field'),
                                saved.blocks.filter((block) => block.kind !== 'field'),
                                'Recovered unsaved typing.',
                            );
                            rebuild(saved);
                        }
                    }
                    base.current = saved.version_id;
                },
                onError: () => setState({ kind: 'refused', message: 'Not saved: please try again.' }),
                onFinish: () => {
                    inFlight.current = false;
                    if (!failed) flush();
                },
            },
        );
    };

    const flushRef = useRef(flush);
    flushRef.current = flush;
    // (ai) Back online, or every ten seconds while failing: send what's waiting.
    useEffect(() => {
        const retry = () => failing.current && flushRef.current();
        window.addEventListener('online', retry);
        const every = window.setInterval(retry, 10000);
        return () => {
            window.removeEventListener('online', retry);
            window.clearInterval(every);
        };
    }, []);

    // (ai) Nothing here that showing a newer version would interrupt or lose.
    const quiet = () =>
        openRef.current === null &&
        !pending.current &&
        !failing.current &&
        !document.querySelector('dialog[open]') &&
        !document.activeElement?.closest('input, textarea, select, [contenteditable="true"]');
    const waitingRef = useRef(waiting);
    waitingRef.current = waiting;
    // (ai) Says what just changed on screen; edits that arrive before it's dismissed add to the same note.
    const tell = (elsewhere: Elsewhere | null) => {
        if (!elsewhere || elsewhere.changes.length === 0) return;
        // (ai) Their undo goes back to a whole earlier version, which would now undo the other edits too.
        setRecovered(null);
        setRenamedFrom(null);
        setNews((before) => ({
            ...elsewhere,
            names: [...new Set([...(before?.names ?? []), ...elsewhere.names])],
            you: elsewhere.you || (before?.you ?? false),
            changes: [
                ...(before?.changes ?? []).filter(
                    (old) => !elsewhere.changes.some((each) => each.section_id === old.section_id),
                ),
                ...elsewhere.changes,
            ],
        }));
    };
    const visiting = useRef(false);
    useEffect(() => {
        const started = router.on('start', () => void (visiting.current = true));
        const finished = router.on('finish', () => void (visiting.current = false));
        return () => {
            started();
            finished();
        };
    }, []);
    const idle = () => !inFlight.current && !visiting.current;
    // (ai) Shows the newest version, unless someone starts typing here before it arrives.
    const catchUp = () => {
        if (!idle() || !quiet()) return;
        router.reload({
            only: ['editor', 'source', 'original'],
            onSuccess: (page) => {
                if (inFlight.current || !quiet()) return;
                const saved = page.props.editor as EditorProps;
                const theirs = waitingRef.current;
                if (canonical(saved.blocks) === canonical(known.current) && !behind.current) {
                    base.current = saved.version_id;
                    setWaiting(null);
                    return;
                }
                rebuild(saved);
                tell(theirs);
                setState({ kind: 'opened', version: saved.version, published: saved.published });
            },
        });
    };
    const heard = (elsewhere: Elsewhere | null) => {
        if (elsewhere) {
            // (ai) The same text under a newer version (it was published): what's typed here carries on from that one.
            if (elsewhere.same) base.current = elsewhere.version_id;
            else {
                waitingRef.current = elsewhere;
                setWaiting(elsewhere);
            }
        }
        if (elsewhere || behind.current) catchUp();
    };
    const people = usePresence({
        agreement: editor.id,
        section: openSection || null,
        base: () => base.current,
        idle,
        onHeard: heard,
    });
    const sectionName = (id: string) => editor.sections.find((section) => section.id === id)?.reference ?? null;

    const catchUpRef = useRef(catchUp);
    catchUpRef.current = catchUp;
    const keeper = useWorkingCopy(
        editor.id,
        () => base.current,
        setTyping,
        (blockId) => {
            openRef.current = blockId;
            setOpenSection(blockId);
            // (ai) Closed without a change: show what was waiting. With one, the save's answer does.
            if (blockId === null) {
                window.setTimeout(() => (waitingRef.current || behind.current) && catchUpRef.current(), 50);
            }
        },
    );
    const rebuildAfterSave = useRef(false);
    // (ai) What became of typing kept from last time: put back as a draft (with an undo), or shown to copy when the
    // agreement changed since and putting it back could overwrite someone's work.
    const [recovered, setRecovered] = useState<
        | { kind: 'restored'; from: string; copy: WorkingCopy }
        | { kind: 'stale'; copy: WorkingCopy }
        | { kind: 'elsewhere'; copy: WorkingCopy }
        | null
    >(null);
    const recoveredOnce = useRef(false);
    // (ai) Changes this browser kept because the server never got them (the page was reloaded while offline): saved
    // now when the agreement hasn't changed since, else reported rather than overwriting newer work.
    const [restoredLocal, setRestoredLocal] = useState<'stale' | null>(null);
    // (ai) "Rename everywhere" is one server step, outside the editor's own undo, so it gets its own: a button, and
    // ⌘Z while nothing else is open, both restoring the draft from before the rename (ED-15).
    const [renamedFrom, setRenamedFrom] = useState<string | null>(null);
    const undoRename = () => {
        const from = renamedFrom;
        if (!from) return;
        setRenamedFrom(null);
        router.post(
            `/agreements/${editor.id}/restores`,
            { base_version_id: base.current, from_version_id: from },
            {
                preserveScroll: true,
                onSuccess: (page) => {
                    const saved = page.props.editor as EditorProps;
                    base.current = saved.version_id;
                    rebuild(saved);
                    setState({ kind: 'saved', version: saved.version });
                },
            },
        );
    };
    const undoRenameRef = useRef(undoRename);
    undoRenameRef.current = undoRename;
    useEffect(() => {
        if (!renamedFrom) return;
        const onKey = (event: KeyboardEvent) => {
            const target = event.target as HTMLElement | null;
            if (target?.closest('input, textarea, select, [contenteditable="true"]')) return;
            if (event.key.toLowerCase() === 'z' && (event.metaKey || event.ctrlKey) && !event.shiftKey) {
                event.preventDefault();
                undoRenameRef.current();
            }
        };
        document.addEventListener('keydown', onKey);
        return () => document.removeEventListener('keydown', onKey);
    }, [renamedFrom]);
    useEffect(() => {
        let draft: { base: string; blocks: Block[]; summaries: string[] } | null = null;
        let typed: KeptTyping | null = null;
        try {
            draft = JSON.parse(window.localStorage.getItem(unsavedKey) ?? 'null');
            typed = takeKeptTyping(editor.id);
            window.localStorage.removeItem(unsavedKey);
        } catch {
            return;
        }
        if (!draft && !typed) return;
        const from = draft?.base ?? typed?.base;
        if (from !== editor.version_id) return setRestoredLocal('stale');
        rebuildAfterSave.current = true;
        if (draft) {
            // (ai) Edits that never reached the server (made offline, then the tab closed): saved now, with the same
            // "Recovered" note and Undo as typing put back, naming what came back (user test: it was easy to miss).
            const tree = typed ? putBack(draft.blocks, typed) : draft.blocks;
            const back = differingSections(tree, editor.blocks, editor);
            save(tree, 'Saved changes made while offline');
            if (back.length === 0) return;
            const names = back.length === 1 ? back[0].reference : `${back[0].reference} and ${back.length - 1} more`;
            return setRecovered({
                kind: 'restored',
                from: editor.version_id,
                copy: {
                    block_id: back[0].id,
                    reference: names,
                    base_version_id: draft.base,
                    edit: { content: [], has_heading: false, heading: null },
                    text: back.map((section) => section.text).join('\n'),
                    saved_at: new Date().toISOString(),
                },
            });
        }
        if (!typed) return;
        // (ai) Typing this browser kept when the page closed: put back at once, where it was typed (the server's copy
        // may still be on its way, and it doesn't know where a just-added clause sat), and not again from the server.
        recoveredOnce.current = true;
        const reference = editor.sections.find((section) => section.id === typed.blockId)?.reference ?? 'a new clause';
        save(putBack(editor.blocks, typed), `Recovered unsaved typing in ${reference}`);
        setRecovered({
            kind: 'restored',
            from: editor.version_id,
            copy: {
                block_id: typed.blockId,
                reference,
                base_version_id: typed.base,
                edit: typed.edit,
                text: editText(typed.edit),
                saved_at: typed.saved_at ?? new Date().toISOString(),
            },
        });
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    useEffect(() => {
        if (recoveredOnce.current || !working_copy) return;
        recoveredOnce.current = true;
        const copy = working_copy;
        const block = findBlock(editor.blocks, copy.block_id);
        const same =
            block &&
            JSON.stringify(block.content) === JSON.stringify(copy.edit.content) &&
            (!copy.edit.has_heading || (block.heading ?? null) === copy.edit.heading);
        if (same) return keeper.done(true);
        if (copy.base_version_id !== editor.version_id) return setRecovered({ kind: 'stale', copy });
        // (ai) Kept moments ago (this tab had no copy of its own): it may still be open in another tab or window, so
        // ask before putting it back here rather than saving over that tab's typing.
        if (Date.now() - new Date(copy.saved_at).getTime() < 120_000) return setRecovered({ kind: 'elsewhere', copy });
        restoreFromServer(copy);
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    const restoreFromServer = (copy: WorkingCopy) => {
        const block = findBlock(editor.blocks, copy.block_id);
        rebuildAfterSave.current = true;
        // (ai) Typing in a clause added just before the page closed: that clause was never saved, so it comes back as
        // a new clause after the last one.
        const recoveredTree = block
            ? replaceBlock(editor.blocks, copy.block_id, copy.edit)
            : withNewClause(editor.blocks, {
                  id: copy.block_id,
                  kind: 'clause',
                  heading: copy.edit.has_heading ? (copy.edit.heading ?? undefined) : undefined,
                  content: copy.edit.content,
                  children: [],
              });
        save(recoveredTree, `Recovered unsaved typing in ${block ? copy.reference : 'a new clause'}`);
        setRecovered({ kind: 'restored', from: editor.version_id, copy });
    };

    const save = (blocks: Block[], summary: string) => {
        pending.current = { blocks, summaries: [...(pending.current?.summaries ?? []), summary] };
        flush();
    };

    const changeFields = (next: Block[], summary: string) => {
        fieldsRef.current = next;
        setFields(next);
        save(withFields(body.current, next), summary);
    };

    const changeChanges = (next: Block[], summary: string) => {
        setChanges(next);
        body.current = [...body.current.filter((block) => block.kind !== 'change'), ...next];
        save(withFields(body.current, fieldsRef.current), summary);
    };

    const persistence = {
        id: editor.id,
        save: (blocks: Block[], summary: string) => {
            body.current = blocks;
            save(withFields(blocks, fieldsRef.current), summary);
        },
        history: history ?? null,
        historyFor,
        loadHistory: (sectionId: string) => {
            setHistoryFor(sectionId);
            router.reload({ only: ['history'], data: { section: sectionId } });
        },
    };

    // (ai) Someone saved the very section that's open here: the one case that can't be combined.
    const clash = openSection
        ? (waiting?.changes.find((change) => change.section_id === openSection && change.kind !== 'moved') ?? null)
        : null;
    const at = (copy: WorkingCopy) => new Date(copy.saved_at).toLocaleTimeString([], { timeStyle: 'short' });

    return (
        <OthersProvider value={people}>
            <KeeperProvider value={keeper}>
                <Page
                    eyebrow={
                        record
                            ? `Original contract · version ${editor.published ?? editor.version}`
                            : signed_version
                              ? `Editing · ${signed_version} is signed`
                              : editor.published
                                ? `Editing · published ${editor.published}`
                                : 'Editing · not yet published'
                    }
                    title={editor.title}
                    wide={beside}
                    aside={
                        <div className="flex flex-col items-end gap-2">
                            {record ? (
                                <LinkButton variant="secondary" href={`/agreements/${editor.id}/versions`}>
                                    Versions
                                </LinkButton>
                            ) : (
                                <>
                                    <div className="flex flex-wrap items-center justify-end gap-2">
                                        <ViewToggle view={view} setView={setView} />
                                        <Button onClick={() => void toPublish()} disabled={leaving}>
                                            {leaving ? 'Saving…' : editor.published ? 'Publish changes…' : 'Publish…'}
                                        </Button>
                                    </div>
                                    <SaveStatus
                                        state={state}
                                        offline={offline || typing === 'failed'}
                                        typing={typing}
                                    />
                                </>
                            )}
                            <AlsoEditing people={people} reference={sectionName} />
                            {waiting && !clash && (
                                <p role="status" className="max-w-xs text-right text-xs text-ink-2">
                                    {whoSaved(waiting)} changed{' '}
                                    {changedSections(waiting)
                                        .map((each) => each.name)
                                        .slice(0, 3)
                                        .join(', ')}
                                    . Shown when you close this section.
                                </p>
                            )}
                        </div>
                    }
                >
                    {clash && (
                        <div className="fixed inset-x-4 bottom-4 z-40 mx-auto max-w-xl shadow-pop">
                            <Callout tone="warning" title={`${whoSaved(waiting!)} changed the section you have open`}>
                                <WordDiff words={clash.words} />
                                <p>
                                    Edits to the same section aren’t combined. If you change it too, their version stays
                                    and your text is kept here to copy.
                                </p>
                            </Callout>
                        </div>
                    )}
                    {news && (
                        <div className="mb-4">
                            <Callout tone="info" title={`${whoSaved(news)} made changes, now shown here`}>
                                <div className="flex flex-wrap items-center justify-between gap-3">
                                    <span className="flex flex-wrap gap-x-3 gap-y-1">
                                        {changedSections(news).map((each) =>
                                            each.removed ? (
                                                <span key={each.id}>{each.name} (removed)</span>
                                            ) : (
                                                <TextButton key={each.id} onClick={() => jumpTo(each.id)}>
                                                    {each.name}
                                                </TextButton>
                                            ),
                                        )}
                                    </span>
                                    <Button variant="quiet" onClick={() => setNews(null)}>
                                        Dismiss
                                    </Button>
                                </div>
                            </Callout>
                        </div>
                    )}
                    {renamedFrom && (
                        <div className="mb-4">
                            <Callout tone="success" title="Renamed everywhere">
                                <div className="flex flex-wrap items-center justify-between gap-3">
                                    <span>
                                        The definition and every use were renamed, as one draft. ⌘Z also undoes it.
                                    </span>
                                    <span className="flex gap-2">
                                        <Button variant="secondary" onClick={undoRename}>
                                            Undo rename
                                        </Button>
                                        <Button variant="quiet" onClick={() => setRenamedFrom(null)}>
                                            Dismiss
                                        </Button>
                                    </span>
                                </div>
                            </Callout>
                        </div>
                    )}
                    {restoredLocal && (
                        <p className="mb-4 rounded-md bg-warning-soft px-4 py-3 text-sm text-warning-ink ring-1 ring-warning-line">
                            Changes you made while offline couldn’t be saved: the agreement changed since.
                        </p>
                    )}
                    {recovered?.kind === 'restored' && (
                        <div className="mb-4">
                            <Callout tone="success" title="Recovered your unsaved typing">
                                <div className="flex flex-wrap items-center justify-between gap-3">
                                    <span>
                                        What you were typing in{' '}
                                        {recovered.copy.reference.includes(' more')
                                            ? recovered.copy.reference
                                            : (editor.sections.find((section) => section.id === recovered.copy.block_id)
                                                  ?.reference ?? recovered.copy.reference)}{' '}
                                        at {at(recovered.copy)}, before the page closed, is back and saved as a draft.
                                    </span>
                                    <span className="flex gap-2">
                                        <Button
                                            variant="secondary"
                                            onClick={() => {
                                                router.post(
                                                    `/agreements/${editor.id}/restores`,
                                                    { base_version_id: base.current, from_version_id: recovered.from },
                                                    {
                                                        preserveScroll: true,
                                                        onSuccess: (page) => rebuild(page.props.editor as EditorProps),
                                                    },
                                                );
                                                setRecovered(null);
                                            }}
                                        >
                                            Undo
                                        </Button>
                                        <Button variant="quiet" onClick={() => setRecovered(null)}>
                                            Dismiss
                                        </Button>
                                    </span>
                                </div>
                            </Callout>
                        </div>
                    )}
                    {notSaved.length > 0 && (
                        <div className="mb-4">
                            <Callout tone="warning" title="Your latest changes weren’t saved">
                                <p className="mb-2">
                                    The same section was changed elsewhere (another tab or person) first, so the editor
                                    now shows that version. Your text is below; copy it back where you need it.
                                </p>
                                <div className="space-y-2">
                                    {notSaved.map((section) => (
                                        <div key={section.id}>
                                            <p className="text-sm font-medium">{section.reference}</p>
                                            <CopyBox text={section.text} wrap name={section.reference} />
                                        </div>
                                    ))}
                                </div>
                                <div className="mt-2 flex justify-end">
                                    <Button variant="secondary" onClick={() => setNotSaved([])}>
                                        Dismiss
                                    </Button>
                                </div>
                            </Callout>
                        </div>
                    )}
                    {recovered?.kind === 'elsewhere' && (
                        <div className="mb-4">
                            <Callout tone="warning" title={`Unsaved typing in ${recovered.copy.reference}`}>
                                <p className="mb-2">
                                    Typed at {at(recovered.copy)} in another tab or window and not saved yet. If that
                                    tab is still open, finish there; otherwise put it back here.
                                </p>
                                <CopyBox text={recovered.copy.text} wrap name="Unsaved typing" />
                                <div className="mt-2 flex justify-end gap-2">
                                    <Button variant="quiet" onClick={() => setRecovered(null)}>
                                        Dismiss
                                    </Button>
                                    <Button onClick={() => restoreFromServer(recovered.copy)}>Put it back here</Button>
                                </div>
                            </Callout>
                        </div>
                    )}
                    {recovered?.kind === 'stale' && (
                        <div className="mb-4">
                            <Callout tone="warning" title="Unsaved typing from last time">
                                <p className="mb-2">
                                    You were typing in {recovered.copy.reference} at {at(recovered.copy)} and it
                                    wasn&apos;t saved. The agreement has changed since, so it wasn&apos;t put back. Copy
                                    it if you still need it:
                                </p>
                                <CopyBox text={recovered.copy.text} wrap name="Unsaved typing" />
                                <div className="mt-2 flex justify-end">
                                    <Button
                                        variant="secondary"
                                        onClick={() => {
                                            keeper.done(true);
                                            setRecovered(null);
                                        }}
                                    >
                                        Discard it
                                    </Button>
                                </div>
                            </Callout>
                        </div>
                    )}
                    {signed_version && (
                        <p className="mb-4 rounded-md bg-warning-soft px-4 py-3 text-sm text-warning-ink ring-1 ring-warning-line">
                            <span className="font-semibold">Version {signed_version} is signed.</span> Edits create a
                            new draft. Version {signed_version} remains in effect until a new version is signed.
                        </p>
                    )}
                    {original && (
                        <OriginalNotice
                            agreement={editor.id}
                            original={original}
                            beside={beside}
                            onBeside={() => setBeside(true)}
                            onCopy={() => setCopying(true)}
                        />
                    )}
                    {source && (
                        <p className="mb-4 flex flex-wrap items-center gap-x-3 gap-y-1 text-sm text-ink-2">
                            <span>
                                Started from “{source.source_title}” version {source.source_version} ·{' '}
                                {source.changes.length === 0
                                    ? 'no changes yet'
                                    : `${source.changes.length} ${source.changes.length === 1 ? 'section' : 'sections'} changed`}
                            </span>
                            <Link href={`/agreements/${editor.id}/comparison`} className="font-medium underline">
                                Compare with the previous agreement
                            </Link>
                        </p>
                    )}
                    <CopyModal
                        agreement={{ id: editor.id, title: editor.title }}
                        open={copying}
                        onClose={() => setCopying(false)}
                    />
                    <div className={beside ? 'items-start gap-6 lg:grid lg:grid-cols-2' : ''}>
                        {original && beside && (
                            <OriginalPane
                                agreement={editor.id}
                                format={original.format}
                                sections={editor.sections}
                                onClose={() => setBeside(false)}
                            />
                        )}
                        <div className="min-w-0">
                            {record ? (
                                <ReadOnly sections={editor.sections} />
                            ) : editor.standard ? (
                                <>
                                    {view === 'editor' && <ExplainerCarousel />}
                                    <StandardAgreement
                                        key={generation}
                                        standard={editor.standard}
                                        fields={fields}
                                        changes={changes}
                                        sections={editor.sections}
                                        printout={view === 'printout'}
                                        publishedChanges={editor.published_changes}
                                        onFields={changeFields}
                                        onChanges={changeChanges}
                                    />
                                </>
                            ) : (
                                <>
                                    {fields.length > 0 && (
                                        <CoverPage
                                            key={generation}
                                            fields={fields}
                                            locked={view === 'printout'}
                                            onChange={changeFields}
                                        />
                                    )}
                                    <AgreementEditor
                                        key={generation}
                                        blocks={body.current}
                                        view={view}
                                        persistence={persistence}
                                        compiled={compiled}
                                    />
                                </>
                            )}
                            {view === 'editor' && !record && (
                                <TermIssues
                                    issues={editor.term_issues}
                                    onStandard={editor.standard !== null}
                                    terms={editor.defined_terms}
                                    renaming={
                                        editor.standard
                                            ? undefined
                                            : {
                                                  agreement: editor.id,
                                                  base: editor.version_id,
                                                  ready: state.kind !== 'saving',
                                                  onRenamed: (page) => {
                                                      const saved = page.props.editor as EditorProps;
                                                      // (ai) The version the rename started from (the form sent it), not
                                                      // base.current, which the new page props may already have moved on.
                                                      setRenamedFrom(editor.version_id);
                                                      base.current = saved.version_id;
                                                      rebuild(saved);
                                                      setState({ kind: 'saved', version: saved.version });
                                                  },
                                              }
                                    }
                                />
                            )}
                        </div>
                    </div>
                </Page>
            </KeeperProvider>
        </OthersProvider>
    );
}

/** (ai) The agreement as it reads, with nothing to edit. */
function ReadOnly({ sections }: { sections: Section[] }) {
    return (
        <Card>
            <div className="space-y-3">
                {sections.map((section) => (
                    <div key={section.id} style={{ marginLeft: `${Math.max(0, section.depth - 1) * 1.5}rem` }}>
                        <ClauseText section={section} />
                    </div>
                ))}
            </div>
        </Card>
    );
}

/** (ai) The sections someone changed, each once, by the name a reader finds it under. */
function changedSections(elsewhere: Elsewhere): { id: string; name: string; removed: boolean }[] {
    const seen = new Map<string, { id: string; name: string; removed: boolean }>();
    for (const change of elsewhere.changes) {
        seen.set(change.section_id, {
            id: change.section_id,
            name: change.after ?? change.before ?? 'An unnumbered section',
            removed: change.kind === 'removed',
        });
    }
    return [...seen.values()];
}

/**
 * (ai) The sections this tab changed (its tree `mine` against `before`, the version it last loaded or saved), as
 * copyable text, numbered as in the latest version. Measured against this tab's own starting point, not the latest
 * version, so another tab's edit isn't offered back (copying it would undo that edit).
 */
function differingSections(
    mine: Block[],
    before: Block[],
    latest: EditorProps,
): { id: string; reference: string; text: string }[] {
    const flat = (blocks: Block[]): Block[] => blocks.flatMap((block) => [block, ...flat(block.children)]);
    const theirs = new Map(flat(before).map((block) => [block.id, block]));
    return flat(mine)
        .filter((block) => {
            const other = theirs.get(block.id);
            return (
                !other ||
                JSON.stringify(other.content) !== JSON.stringify(block.content) ||
                (other.heading ?? null) !== (block.heading ?? null)
            );
        })
        .map((block) => ({
            id: block.id,
            reference:
                latest.sections.find((section) => section.id === block.id)?.reference ??
                (block.kind === 'title' ? 'The title' : 'A new section'),
            text: editText({
                content: block.content,
                has_heading: block.heading !== undefined,
                heading: block.heading ?? null,
            }),
        }))
        .filter((section) => section.text.trim() !== '');
}

/**
 * (ai) The tree with kept typing put back: into its section, or, for a clause added just before the page closed (never
 * saved), as a new clause where it was typed: after the section it followed, else first under its parent, else after
 * the last clause.
 */
function putBack(blocks: Block[], typed: KeptTyping): Block[] {
    if (findBlock(blocks, typed.blockId)) return replaceBlock(blocks, typed.blockId, typed.edit);
    const clause: Block = {
        id: typed.blockId,
        kind: 'clause',
        heading: typed.edit.has_heading ? (typed.edit.heading ?? undefined) : undefined,
        content: typed.edit.content,
        children: [],
    };
    const place = typed.place;
    const tree = structuredClone(blocks);
    const into = (list: Block[]): boolean => {
        const at = place?.after ? list.findIndex((block) => block.id === place.after) : -1;
        if (at >= 0) {
            list.splice(at + 1, 0, clause);
            return true;
        }
        for (const block of list) {
            if (place?.parent && block.id === place.parent && !place.after) {
                block.children.unshift(clause);
                return true;
            }
            if (into(block.children)) return true;
        }
        return false;
    };
    return place && into(tree) ? tree : withNewClause(blocks, clause);
}

/** (ai) Kept typing as plain words, for the "recovered" note. */
function editText(edit: WorkingEdit): string {
    const words = edit.content.map((span) => (span.type === 'text' ? span.text : '…')).join('');
    return edit.has_heading && edit.heading ? `${titled(edit.heading)} ${words}` : words;
}

/** (ai) The tree with a clause added after the last top-level clause (before a closing signature block, if any). */
function withNewClause(blocks: Block[], clause: Block): Block[] {
    const last = blocks.map((block) => block.kind).lastIndexOf('clause');
    return last < 0 ? [...blocks, clause] : [...blocks.slice(0, last + 1), clause, ...blocks.slice(last + 1)];
}

function findBlock(blocks: Block[], id: string): Block | undefined {
    for (const block of blocks) {
        if (block.id === id) return block;
        const inside = findBlock(block.children ?? [], id);
        if (inside) return inside;
    }
    return undefined;
}

/** (ai) The tree with one block's words (and heading, when kept) replaced by recovered typing. */
function replaceBlock(blocks: Block[], id: string, edit: WorkingEdit): Block[] {
    return blocks.map((block) =>
        block.id === id
            ? {
                  ...block,
                  content: edit.content,
                  ...(edit.has_heading ? { heading: edit.heading ?? undefined } : {}),
              }
            : { ...block, children: replaceBlock(block.children ?? [], id, edit) },
    );
}

function SaveStatus({ state, offline, typing }: { state: SaveState; offline: boolean; typing: TypingState }) {
    // (ai) No draft numbers here: authors care that it's saved, and whether there's anything unpublished. It never
    // says "Saved" unless the server has the text: typing in an open section counts once it's been kept (ED-2/5).
    const notSaved =
        'Not saved: you’re offline or the server didn’t answer. Keep this tab open; it saves when the connection is back.';
    const opened =
        state.kind === 'opened' && state.published && state.version === `${state.published}.0`
            ? `Published ${state.published} · No unpublished changes`
            : 'Unpublished changes';
    const text = offline
        ? notSaved
        : state.kind === 'refused'
          ? state.message
          : state.kind === 'saving' || typing === 'pending'
            ? 'Saving…'
            : typing === 'kept'
              ? 'Saved'
              : state.kind === 'saved'
                ? 'Saved · Visible to your team until published'
                : opened;
    const spoken = offline ? notSaved : state.kind === 'refused' ? state.message : state.kind === 'saved' ? text : '';
    const danger = offline || state.kind === 'refused';

    return (
        <>
            {/* (ai) Shown, not spoken at every pause: "Saving… Saved" would talk over the typing echo. One status
                element stays mounted for the page's life and only its text changes, so a screen reader hears "Not
                saved", a refusal and a committed save (ED-5 review, A11Y-46). */}
            <p
                aria-hidden
                className={`max-w-xs text-right text-xs ${danger ? 'font-medium text-danger-ink' : 'text-ink-3'}`}
            >
                {text}
            </p>
            <p role="status" className="sr-only">
                {spoken}
            </p>
        </>
    );
}
