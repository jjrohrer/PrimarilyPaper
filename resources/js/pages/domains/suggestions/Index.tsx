import { Form, Link } from '@inertiajs/react';

import { AskAi, Badge, Button, Card, FoldedFingerprint, Page, TextArea, WordDiff } from '../../../ui';
import type { Fingerprint, WordChange } from '../../../ui';

type Status = 'open' | 'accepted' | 'rejected' | 'superseded';

interface Suggestion {
    id: string;
    position: number;
    kind: 'reword' | 'move' | 'delete' | 'add_change' | 'rename_term';
    section_id: string;
    section: string | null;
    rationale: string;
    status: Status;
    words: WordChange[];
    moves_to: string | null;
    removes: string[];
    renames: string | null;
    conflict: string | null;
}

interface Comment {
    id: string;
    author: string;
    body: string;
    created_at: string;
}

interface Cluster {
    id: string;
    reviewer: string;
    client: string;
    summary: string;
    base_version: string;
    created_at: string;
    open_count: number;
    suggestions: Suggestion[];
    comments: Comment[];
}

interface Props {
    agreement: { id: string; title: string; version: string };
    clusters: Cluster[];
    fingerprint: Fingerprint;
    /** (ai) The version everyone signed, if any. */
    signed_version: string | null;
}

const kindLabel = {
    reword: 'Reword',
    move: 'Move',
    delete: 'Delete',
    add_change: 'Add a Change',
    rename_term: 'Rename a term',
};

export default function Index({ agreement, clusters, fingerprint, signed_version }: Props) {
    const base = `/agreements/${agreement.id}`;

    return (
        <Page
            eyebrow={`Suggestions · current version ${short(agreement.version)}`}
            title={agreement.title}
            aside={<FoldedFingerprint fingerprint={fingerprint} />}
        >
            <p className="mb-6 text-sm text-stone-600">
                AIs, and the other side through{' '}
                <Link href={`${base}/review-invitations`} className="underline">
                    counterparty review
                </Link>
                , propose changes in clusters. Accept or reject each one, or a whole cluster; accepting saves a new
                version. See also{' '}
                <Link href={`${base}/reviews`} className="underline">
                    AI reviews
                </Link>
                .
            </p>

            {/* (ai) Accepting saves a draft (1.0.1); the next step is publishing it, which happens on Versions. */}
            {!agreement.version.endsWith('.0') && (
                <p className="mb-6 flex flex-wrap items-center gap-3 rounded-md bg-sky-50 px-3 py-2 text-sm text-sky-950 ring-1 ring-sky-200">
                    <span>What you accepted is saved as a draft. Publish it as a new version to send it.</span>
                    <Link href={`${base}/versions`} className="font-medium underline">
                        Review and publish →
                    </Link>
                </p>
            )}
            {signed_version && (
                <p className="mb-6 rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-950 ring-1 ring-amber-300">
                    Version {signed_version} is signed by everyone. Accepting a suggestion saves a new draft; it only
                    replaces {signed_version} once you publish it and everyone signs it again.
                </p>
            )}

            {clusters.length === 0 && (
                <div className="mb-6 space-y-4">
                    <Card title="No suggestions yet" muted>
                        <p className="text-sm text-stone-600">
                            Suggestions from an AI, or from the other side&apos;s review, land here for you to accept or
                            reject.
                        </p>
                    </Card>
                    <AskAi title={agreement.title} task="suggest" />
                </div>
            )}

            <div className="space-y-6">
                {clusters.map((cluster) => (
                    <Card
                        key={cluster.id}
                        title={
                            <span className="flex flex-wrap items-center gap-2">
                                {cluster.reviewer}
                                <span className="font-normal text-stone-500">
                                    via {cluster.client} · written for version {short(cluster.base_version)}
                                </span>
                                <Badge>{cluster.open_count} open</Badge>
                            </span>
                        }
                    >
                        <p>{cluster.summary}</p>

                        {cluster.open_count > 0 && <Decide action={`${base}/clusters/${cluster.id}`} all />}

                        <ol className="mt-4 divide-y divide-stone-200 border-t border-stone-200">
                            {cluster.suggestions.map((suggestion) => (
                                <SuggestionRow
                                    key={suggestion.id}
                                    suggestion={suggestion}
                                    action={`${base}/suggestions/${suggestion.id}`}
                                />
                            ))}
                        </ol>

                        <Comments cluster={cluster} action={`${base}/clusters/${cluster.id}/comments`} />
                    </Card>
                ))}
            </div>
        </Page>
    );
}

function SuggestionRow({ suggestion, action }: { suggestion: Suggestion; action: string }) {
    const open = suggestion.status === 'open';

    return (
        <li className={`space-y-2 py-4 ${open ? '' : 'opacity-70'}`}>
            <div className="flex flex-wrap items-center gap-2 text-sm">
                <Badge>{kindLabel[suggestion.kind]}</Badge>
                <span className="font-medium">{suggestion.section ?? suggestion.section_id}</span>
                {!open && (
                    <Badge tone={suggestion.status === 'accepted' ? 'info' : 'neutral'}>{suggestion.status}</Badge>
                )}
            </div>

            {(suggestion.kind === 'reword' || suggestion.kind === 'add_change') && suggestion.words.length > 0 && (
                <WordDiff words={suggestion.words} />
            )}
            {suggestion.kind === 'move' && suggestion.moves_to && (
                <p className="text-sm">
                    Moves {suggestion.section} with everything under it, to become {suggestion.moves_to}.
                </p>
            )}
            {suggestion.kind === 'rename_term' && suggestion.renames && <p className="text-sm">{suggestion.renames}</p>}
            {suggestion.kind === 'rename_term' && suggestion.words.length > 0 && <WordDiff words={suggestion.words} />}
            {suggestion.kind === 'delete' && suggestion.removes.length > 0 && (
                <p className="text-sm">Removes {suggestion.removes.join(', ')}.</p>
            )}

            <p className="text-sm text-stone-600">{suggestion.rationale}</p>

            {open && suggestion.conflict && (
                <p className="rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-900 ring-1 ring-amber-300">
                    {suggestion.conflict}
                </p>
            )}
            {open && <Decide action={action} blocked={suggestion.conflict !== null} />}
        </li>
    );
}

/** (ai) Accept and Reject as two small forms, so each is a plain PUT with its decision. */
function Decide({ action, all = false, blocked = false }: { action: string; all?: boolean; blocked?: boolean }) {
    const what = all ? ' all open' : '';

    return (
        <div className="mt-3 flex flex-wrap gap-2">
            {(['accept', 'reject'] as const).map((decision) => (
                <Form key={decision} action={action} method="put" options={{ preserveScroll: true }}>
                    {({ processing }) => (
                        <>
                            <input type="hidden" name="decision" value={decision} />
                            <Button
                                type="submit"
                                variant={decision === 'reject' ? 'danger' : 'secondary'}
                                disabled={processing || (decision === 'accept' && blocked)}
                            >
                                {decision === 'accept' ? `Accept${what}` : `Reject${what}`}
                            </Button>
                        </>
                    )}
                </Form>
            ))}
        </div>
    );
}

function Comments({ cluster, action }: { cluster: Cluster; action: string }) {
    return (
        <div className="mt-4 border-t border-stone-200 pt-4">
            {cluster.comments.length > 0 && (
                <ul className="mb-4 space-y-3">
                    {cluster.comments.map((comment) => (
                        <li key={comment.id} className="text-sm">
                            <span className="font-medium">{comment.author}</span>
                            <p className="whitespace-pre-line text-stone-700">{comment.body}</p>
                        </li>
                    ))}
                </ul>
            )}
            <Form action={action} method="post" resetOnSuccess options={{ preserveScroll: true }} className="space-y-2">
                {({ errors, processing }) => (
                    <>
                        <TextArea label="Comment on this cluster" name="body" rows={2} error={errors.body} required />
                        <Button type="submit" variant="secondary" disabled={processing}>
                            Comment
                        </Button>
                    </>
                )}
            </Form>
        </div>
    );
}

/** (ai) "2.1.0" reads as "2.1", the way versions are numbered everywhere else; a draft after 2.1 reads as such. */
function short(version: string): string {
    const [major, minor, draft] = version.split('.');
    if (draft === undefined || draft === '0') return `${major}.${minor}`;
    return `${major}.${minor} + unpublished changes`;
}
