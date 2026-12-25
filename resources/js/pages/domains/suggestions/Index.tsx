import { Form, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import {
    AskAi,
    Badge,
    Button,
    Card,
    FoldedFingerprint,
    Modal,
    ModalButtons,
    Page,
    TextArea,
    TextButton,
    WordDiff,
} from '../../../ui';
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
    /** (ai) Why it wasn't accepted, as the reviewer reads it. */
    decision_reason: string | null;
    /** (ai) Who else has an open proposal for the same section; accepting this one closes theirs. */
    competing: string[];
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
            <p className="mb-6 text-sm text-ink-2">
                Proposed changes from AI tools and from{' '}
                <Link href={`${base}/review-invitations`} className="underline">
                    people you asked to review
                </Link>
                .{' '}
                <Link href={`${base}/reviews`} className="underline">
                    AI reviews
                </Link>
            </p>

            {/* (ai) Accepting saves a draft (1.0.1); the next step is publishing it, which happens on Versions. */}
            {!agreement.version.endsWith('.0') && (
                <p className="mb-6 flex flex-wrap items-center gap-3 rounded-md bg-info-soft px-3 py-2 text-sm text-info-ink ring-1 ring-info-line">
                    <span>Accepted changes are saved in a draft.</span>
                    <Link href={`${base}/versions`} className="font-medium underline">
                        Publish a new version
                    </Link>
                </p>
            )}
            {signed_version && (
                <p className="mb-6 rounded-md bg-warning-soft px-3 py-2 text-sm text-warning-ink ring-1 ring-warning-line">
                    Version {signed_version} is signed and remains in effect until a new version is signed.
                </p>
            )}

            {clusters.length === 0 && (
                <div className="mb-6 space-y-4">
                    <Card title="No suggestions yet" muted>
                        <p className="text-sm text-ink-2">
                            Proposed changes from AI tools and from people you ask to review appear here.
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
                                <span className="font-normal text-ink-3">
                                    via {cluster.client} · written for version {short(cluster.base_version)}
                                </span>
                                <Badge>{cluster.open_count} open</Badge>
                            </span>
                        }
                    >
                        <p>{cluster.summary}</p>

                        {cluster.open_count > 0 && <Decide action={`${base}/clusters/${cluster.id}`} all />}

                        <ol className="mt-4 divide-y divide-line-soft border-t border-line-soft">
                            {cluster.suggestions.map((suggestion) => (
                                <SuggestionRow
                                    key={suggestion.id}
                                    suggestion={suggestion}
                                    action={`${base}/suggestions/${suggestion.id}`}
                                    editUrl={`${base}/edit`}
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

function SuggestionRow({ suggestion, action, editUrl }: { suggestion: Suggestion; action: string; editUrl: string }) {
    const open = suggestion.status === 'open';

    return (
        <li className={`space-y-2 py-4 ${open ? '' : 'opacity-70'}`}>
            <div className="flex flex-wrap items-center gap-2 text-sm">
                <span className="text-ink-3">{kindLabel[suggestion.kind]}:</span>
                <span className="font-medium">{suggestion.section ?? suggestion.section_id}</span>
                {!open && (
                    <Badge tone={suggestion.status === 'accepted' ? 'info' : 'neutral'}>
                        {suggestion.status === 'accepted'
                            ? 'Accepted'
                            : suggestion.status === 'superseded'
                              ? 'Closed: another proposal for this section was accepted'
                              : 'Rejected'}
                    </Badge>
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

            <p className="text-sm text-ink-2">{suggestion.rationale}</p>
            {(suggestion.status === 'rejected' || suggestion.status === 'superseded') && suggestion.decision_reason && (
                <p className="border-l-2 border-line pl-3 text-sm whitespace-pre-wrap">
                    <span className="text-ink-3">Not accepted because: </span>
                    {suggestion.decision_reason}
                </p>
            )}

            {open && suggestion.conflict && (
                <p className="rounded-md bg-warning-soft px-3 py-2 text-sm text-warning-ink ring-1 ring-warning-line">
                    {suggestion.conflict}
                </p>
            )}
            {open && suggestion.competing.length > 0 && (
                <p className="rounded-md bg-warning-soft px-3 py-2 text-sm text-warning-ink ring-1 ring-warning-line">
                    Clashes with the proposal from {suggestion.competing.join(' and ')} for this section. Accepting one
                    closes the other.
                </p>
            )}
            {open && (
                <Decide
                    action={action}
                    blocked={suggestion.conflict !== null}
                    editUrl={editUrl}
                    competing={suggestion.competing}
                />
            )}
            {suggestion.status === 'rejected' && <Reopen action={action} />}
        </li>
    );
}

/**
 * (ai) Accept, accept then edit (a counter-proposal: the reviewer later sees "Accepted with changes"), or reject with
 * an optional reason, which reaches the reviewer as a comment. Each is a plain PUT with its decision.
 */
function Decide({
    action,
    all = false,
    blocked = false,
    editUrl,
    competing = [],
}: {
    action: string;
    all?: boolean;
    blocked?: boolean;
    editUrl?: string;
    competing?: string[];
}) {
    const what = all ? ' all open' : '';
    const [rejecting, setRejecting] = useState(false);
    // (ai) Accepting one of two clashing proposals closes the other: say so first, and let the sender tell its author
    // why (lawyer round 4, item 3).
    const [closing, setClosing] = useState(false);

    return (
        <div className="mt-3 space-y-2">
            <div className="flex flex-wrap gap-2">
                <Form action={action} method="put" options={{ preserveScroll: true }}>
                    {({ processing }) => (
                        <>
                            <input type="hidden" name="decision" value="accept" />
                            <Button
                                type={competing.length > 0 ? 'button' : 'submit'}
                                variant="secondary"
                                disabled={processing || blocked}
                                onClick={competing.length > 0 ? () => setClosing(true) : undefined}
                            >
                                Accept{what}
                                {competing.length > 0 && '…'}
                            </Button>
                        </>
                    )}
                </Form>
                {editUrl && (
                    <Button
                        type="button"
                        variant="secondary"
                        disabled={blocked}
                        onClick={() =>
                            router.put(action, { decision: 'accept' }, { onSuccess: () => router.visit(editUrl) })
                        }
                    >
                        Accept and edit
                    </Button>
                )}
                {!rejecting && (
                    <Button type="button" variant="danger" onClick={() => setRejecting(true)}>
                        Reject{what}…
                    </Button>
                )}
            </div>
            <Modal open={closing} onClose={() => setClosing(false)} title="Accept this proposal?">
                <Form
                    action={action}
                    method="put"
                    options={{ preserveScroll: true }}
                    onSuccess={() => setClosing(false)}
                    className="space-y-3"
                >
                    {({ processing }) => (
                        <>
                            <input type="hidden" name="decision" value="accept" />
                            <p className="text-sm text-ink-2">
                                {competing.join(' and ')} proposed something else for this section. Accepting this one
                                closes that proposal, and they&apos;ll see it wasn&apos;t accepted because another one
                                was chosen.
                            </p>
                            <TextArea label="Reason for them (optional)" name="reason" rows={2} />
                            <ModalButtons
                                processing={processing}
                                onCancel={() => setClosing(false)}
                                label="Accept and close theirs"
                            />
                        </>
                    )}
                </Form>
            </Modal>
            {rejecting && (
                <Form
                    action={action}
                    method="put"
                    options={{ preserveScroll: true }}
                    onSuccess={() => setRejecting(false)}
                    className="space-y-2"
                >
                    {({ processing }) => (
                        <>
                            <input type="hidden" name="decision" value="reject" />
                            <TextArea label="Reason (optional, shown to the reviewer)" name="reason" rows={2} />
                            <div className="flex gap-2">
                                <Button type="submit" variant="danger" disabled={processing}>
                                    Reject{what}
                                </Button>
                                <Button type="button" variant="secondary" onClick={() => setRejecting(false)}>
                                    Cancel
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            )}
        </div>
    );
}

/** (ai) Undo a rejection: the suggestion is open again. */
function Reopen({ action }: { action: string }) {
    return (
        <Form action={action} method="put" options={{ preserveScroll: true }} className="mt-2">
            {({ processing }) => (
                <>
                    <input type="hidden" name="decision" value="reopen" />
                    <TextButton type="submit" disabled={processing} className="text-sm text-ink-2">
                        Undo rejection
                    </TextButton>
                </>
            )}
        </Form>
    );
}

function Comments({ cluster, action }: { cluster: Cluster; action: string }) {
    return (
        <div className="mt-4 border-t border-line-soft pt-4">
            {cluster.comments.length > 0 && (
                <ul className="mb-4 space-y-3">
                    {cluster.comments.map((comment) => (
                        <li key={comment.id} className="text-sm">
                            <span className="font-medium">{comment.author}</span>
                            <p className="whitespace-pre-line text-ink-2">{comment.body}</p>
                        </li>
                    ))}
                </ul>
            )}
            <Form action={action} method="post" resetOnSuccess options={{ preserveScroll: true }} className="space-y-2">
                {({ errors, processing }) => (
                    <>
                        <TextArea label="Comment" name="body" rows={2} error={errors.body} required />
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
