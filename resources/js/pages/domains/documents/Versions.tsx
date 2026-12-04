import { Form, Link } from '@inertiajs/react';

import { Badge, Button, Card, Page, WordDiff } from '../../../ui';
import type { WordChange } from '../../../ui';

interface NetChange {
    kind: 'added' | 'removed' | 'reworded' | 'moved';
    section_id: string;
    before: string | null;
    after: string | null;
    words: WordChange[];
}

interface Publication {
    number: string;
    previous: string | null;
    collapses_from: string | null;
    collapses_to: string | null;
    collapsed_count: number;
    published_by: string | null;
    published_at: string;
    content_hash: string;
    changes: NetChange[];
}

interface Props {
    publications: {
        id: string;
        title: string;
        pending: { drafts: number; since: string | null; latest_draft: string; changes: NetChange[] } | null;
        published: Publication[];
    };
}

/**
 * (ai) An agreement's versions. Authors make as many drafts as they like; publishing collapses them into one
 * version that readers see, described only by its net change, section by section.
 */
export default function Versions({ publications }: Props) {
    const { id, title, pending, published } = publications;

    return (
        <Page eyebrow="Versions" title={title}>
            <p className="mb-6 max-w-2xl text-sm text-stone-600">
                Drafts are your working versions; readers never see them. Publishing collapses every draft since the
                last published version into one version, described only by what actually changed.{' '}
                <Link href={`/agreements/${id}/edit`} className="underline">
                    Edit the agreement
                </Link>
                . See also{' '}
                <Link href={`/agreements/${id}/suggestions`} className="underline">
                    Suggestions
                </Link>{' '}
                and{' '}
                <Link href={`/agreements/${id}/signatures`} className="underline">
                    Signatures
                </Link>{' '}
                (only a published version can be signed).
            </p>

            {pending ? (
                <Card
                    title={`Ready to publish: ${pending.drafts} draft${pending.drafts === 1 ? '' : 's'} since ${pending.since ?? 'the start'}`}
                >
                    <p className="mb-3 text-sm text-stone-600">
                        Readers will see {pending.changes.length} change{pending.changes.length === 1 ? '' : 's'}, not{' '}
                        {pending.drafts} draft{pending.drafts === 1 ? '' : 's'}. Newest draft: {pending.latest_draft}.
                    </p>
                    <Changes changes={pending.changes} />
                    <Form
                        action={`/agreements/${id}/versions`}
                        method="post"
                        className="mt-4 flex flex-wrap items-center gap-4"
                    >
                        {({ processing }) => (
                            <>
                                {published.length > 0 && (
                                    <fieldset className="flex items-center gap-3 text-sm">
                                        <legend className="sr-only">Size of change</legend>
                                        <label className="flex items-center gap-1">
                                            <input type="radio" name="bump" value="minor" defaultChecked /> Minor
                                        </label>
                                        <label className="flex items-center gap-1">
                                            <input type="radio" name="bump" value="major" /> Major
                                        </label>
                                    </fieldset>
                                )}
                                {published.length === 0 && <input type="hidden" name="bump" value="minor" />}
                                <Button type="submit" disabled={processing}>
                                    Publish {published.length === 0 ? '1.0' : ''}
                                </Button>
                            </>
                        )}
                    </Form>
                </Card>
            ) : (
                <Card title="Nothing to publish" muted>
                    <p className="text-sm text-stone-600">
                        {published.length === 0
                            ? 'There are no drafts yet.'
                            : 'No drafts since the last published version, or they add up to no change.'}
                    </p>
                </Card>
            )}

            <h2 className="mt-10 mb-3 text-lg font-semibold">Published</h2>
            {published.length === 0 && <p className="text-sm text-stone-500">Nothing published yet.</p>}
            <ol className="space-y-4">
                {published.map((publication) => (
                    <li key={publication.number}>
                        <Card
                            title={
                                <span className="flex flex-wrap items-center gap-2">
                                    <Badge tone="info">{publication.number}</Badge>
                                    <span className="font-normal text-stone-500">
                                        {publication.published_by ?? 'Someone'} ·{' '}
                                        {new Date(publication.published_at).toLocaleString()}
                                        {publication.collapsed_count > 0 &&
                                            ` · collapses ${publication.collapsed_count} draft${publication.collapsed_count === 1 ? '' : 's'}` +
                                                (publication.collapses_from &&
                                                publication.collapses_to &&
                                                publication.collapses_from !== publication.collapses_to
                                                    ? ` (${publication.collapses_from} to ${publication.collapses_to})`
                                                    : '')}
                                    </span>
                                </span>
                            }
                        >
                            <p className="mb-2 text-sm text-stone-600">
                                {publication.previous
                                    ? `Since ${publication.previous}: ${publication.changes.length} change${publication.changes.length === 1 ? '' : 's'}.`
                                    : 'The first published version.'}
                            </p>
                            {publication.previous && <Changes changes={publication.changes} />}
                            <p className="mt-2 font-mono text-[11px] break-all text-stone-400">
                                sha256 {publication.content_hash}
                            </p>
                        </Card>
                    </li>
                ))}
            </ol>
        </Page>
    );
}

const label = { added: 'Added', removed: 'Removed', reworded: 'Reworded', moved: 'Moved' };

function Changes({ changes }: { changes: NetChange[] }) {
    if (changes.length === 0) return <p className="text-sm text-stone-500">No changes.</p>;

    return (
        <ul className="divide-y divide-stone-200 rounded-md border border-stone-200 text-sm">
            {changes.map((change, index) => (
                <li key={`${change.section_id}-${change.kind}-${index}`} className="space-y-1 px-3 py-2">
                    <div className="flex flex-wrap items-center gap-2">
                        <Badge>{label[change.kind]}</Badge>
                        <span className="font-medium">
                            {change.kind === 'moved'
                                ? `${change.before} → ${change.after}`
                                : (change.after ?? change.before)}
                        </span>
                    </div>
                    {change.kind === 'reworded' && <WordDiff words={change.words} />}
                </li>
            ))}
        </ul>
    );
}
