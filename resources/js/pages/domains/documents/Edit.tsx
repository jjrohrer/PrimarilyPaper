import { router } from '@inertiajs/react';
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
import { LinkButton, Page } from '../../../ui';
import type { Section } from '../../../ui';

interface EditorProps {
    id: string;
    title: string;
    version_id: string;
    version: string;
    content_hash: string;
    published: string | null;
    blocks: Block[];
    sections: Section[];
    /** (ai) The standard terms this agreement is built on (locked), or null when written from scratch. */
    standard: string | null;
    term_issues: TermIssue[];
    defined_terms: DefinedTerm[];
}

type SaveState =
    | { kind: 'opened'; version: string; published: string | null }
    | { kind: 'saved'; version: string }
    | { kind: 'saving' }
    | { kind: 'refused'; message: string };

/**
 * (ai) The real block editor. Each change is saved straight away as the next draft: the whole tree, the version it
 * started from, and a one-line summary. Saves go one at a time; changes made while one is in flight are combined
 * into the next. If someone else saved first, the server refuses, and the editor reloads the latest version.
 */
export default function Edit({
    editor,
    history,
    signed_version,
}: {
    editor: EditorProps;
    history?: SectionRevision[] | null;
    /** (ai) The newest version everyone signed, if any. */
    signed_version: string | null;
}) {
    const [view, setView] = useState<View>('editor');
    const [state, setState] = useState<SaveState>({
        kind: 'opened',
        version: editor.version,
        published: editor.published,
    });
    const [historyFor, setHistoryFor] = useState<string | null>(null);
    // (ai) Bumped to rebuild the editor from the server's tree after a refused save.
    const [generation, setGeneration] = useState(0);
    const base = useRef(editor.version_id);
    const pending = useRef<{ blocks: Block[]; summaries: string[] } | null>(null);
    const inFlight = useRef(false);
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
        () => ({ blocks: editor.blocks.filter((block) => block.kind !== 'field'), sections: editor.sections }),
        [editor.blocks, editor.sections],
    );

    useEffect(() => {
        if (!inFlight.current) base.current = editor.version_id;
    }, [editor.version_id]);

    // (ai) Starts the editor again from a tree the server saved (after a refused save, or a rename it made itself).
    const rebuild = (saved: EditorProps) => {
        body.current = saved.blocks.filter((block) => block.kind !== 'field');
        fieldsRef.current = saved.blocks.filter((block) => block.kind === 'field');
        setFields(fieldsRef.current);
        setChanges(saved.blocks.filter((block) => block.kind === 'change'));
        setGeneration((count) => count + 1);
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

        router.post(
            `/agreements/${editor.id}/drafts`,
            {
                base_version_id: sentFrom,
                blocks: sent,
                summary:
                    summaries.length === 1
                        ? summaries[0]
                        : `${summaries[summaries.length - 1]} (and ${summaries.length - 1} more)`,
            },
            {
                preserveScroll: true,
                preserveState: true,
                only: historyRef.current ? ['editor', 'history'] : ['editor'],
                onSuccess: (page) => {
                    const saved = page.props.editor as EditorProps;
                    // (ai) A refused save leaves the server's newest tree different from the one this tab sent
                    // (someone else saved first, or the tree was invalid), so compare trees, not version numbers.
                    if (saved.version_id === sentFrom || canonical(saved.blocks) !== expected) {
                        pending.current = null;
                        setState({
                            kind: 'refused',
                            message: `Not saved: the agreement changed elsewhere. Showing the latest (${saved.version}).`,
                        });
                        rebuild(saved);
                    } else {
                        setState({ kind: 'saved', version: saved.version });
                    }
                    base.current = saved.version_id;
                },
                onError: () => setState({ kind: 'refused', message: 'Not saved: please try again.' }),
                onFinish: () => {
                    inFlight.current = false;
                    flush();
                },
            },
        );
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

    return (
        <Page
            eyebrow={
                signed_version
                    ? `Editing · ${signed_version} is signed`
                    : editor.published
                      ? `Editing · published ${editor.published}`
                      : 'Editing · not yet published'
            }
            title={editor.title}
            aside={
                <div className="flex flex-col items-end gap-2">
                    <div className="flex flex-wrap items-center justify-end gap-2">
                        <ViewToggle view={view} setView={setView} />
                        <LinkButton href={`/agreements/${editor.id}/versions`}>
                            {editor.published ? 'Publish changes…' : 'Publish…'}
                        </LinkButton>
                    </div>
                    <SaveStatus state={state} />
                </div>
            }
        >
            {signed_version && (
                <p className="mb-4 rounded-md bg-amber-50 px-4 py-3 text-sm text-amber-950 ring-1 ring-amber-300">
                    <span className="font-semibold">Version {signed_version} is signed by everyone.</span> What you
                    change here becomes a new version. It changes nothing for anyone until you publish it and everyone
                    signs it again; until then, the signed {signed_version} is the agreement.
                </p>
            )}
            <p className="mb-4 text-sm text-stone-600">
                Every edit saves straight away, for your team only. The other side sees it once you publish. Each
                section&apos;s history shows who changed what.
            </p>
            {editor.standard ? (
                <>
                    {view === 'editor' && <ExplainerCarousel />}
                    <StandardAgreement
                        key={generation}
                        standard={editor.standard}
                        fields={fields}
                        changes={changes}
                        sections={editor.sections}
                        printout={view === 'printout'}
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
            {view === 'editor' && (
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
                                      base.current = saved.version_id;
                                      rebuild(saved);
                                      setState({ kind: 'saved', version: saved.version });
                                  },
                              }
                    }
                />
            )}
        </Page>
    );
}

function SaveStatus({ state }: { state: SaveState }) {
    // (ai) No draft numbers here: authors care that it's saved, and whether there's anything unpublished.
    const opened =
        state.kind === 'opened' && state.published && state.version === `${state.published}.0`
            ? `Published ${state.published} · nothing unpublished`
            : 'Unpublished changes';
    const text =
        state.kind === 'opened'
            ? opened
            : state.kind === 'saving'
              ? 'Saving…'
              : state.kind === 'saved'
                ? 'Saved ✓ · unpublished'
                : state.message;

    return (
        <p
            aria-live="polite"
            className={`max-w-xs text-right text-xs ${state.kind === 'refused' ? 'text-red-700' : 'text-stone-500'}`}
        >
            {text}
        </p>
    );
}
