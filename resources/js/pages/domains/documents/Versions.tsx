import { Form, Link, router } from '@inertiajs/react';

import { Badge, Button, Card, LinkButton, Page } from '../../../ui';
import { when } from '../../../signing/SignerList';
import { NetChanges, type NetChange } from '../../../versions/NetChanges';

interface Publication {
    version_id: string;
    number: string;
    previous: string | null;
    collapses_from: string | null;
    collapses_to: string | null;
    collapsed_count: number;
    published_by: string | null;
    published_at: string;
    content_hash: string;
    changes: NetChange[];
    major: boolean;
}

interface Props {
    /** (ai) The newest version everyone signed, if any. */
    signed_version: string | null;
    publications: {
        id: string;
        title: string;
        pending: {
            drafts: number;
            since: string | null;
            latest_draft: string;
            changes: NetChange[];
        } | null;
        published: Publication[];
        current_version_id: string | null;
        current_content_hash: string | null;
        comparison: { from: string; to: string; changes: NetChange[] } | null;
    };
}

/**
 * (ai) An agreement's versions. Authors make as many drafts as they like; publishing collapses them into one
 * version that readers see, described only by its net change, section by section.
 */
export default function Versions({ publications, signed_version }: Props) {
    const { id, title, pending, published, current_version_id, current_content_hash, comparison } = publications;
    // (ai) The newest published version whose text the agreement reads as right now, if any.
    const current = published.find((publication) => publication.content_hash === current_content_hash);

    return (
        <Page eyebrow="Versions" title={title}>
            <p className="mb-6 max-w-2xl text-sm text-stone-600">
                Your edits save as drafts that only your team sees. When it&apos;s ready, publish it: that fixes the
                text as a numbered version (1.0, 1.1, …) that the other side can review and everyone can sign. Going
                back to an older version keeps everything; it just becomes the newest draft.{' '}
                <Link href={`/agreements/${id}/edit`} className="underline">
                    Back to editing
                </Link>
            </p>

            {published.length > 0 && !pending && signed_version === published[0].number && (
                <div className="mb-6">
                    <Card title={`Version ${signed_version} is signed by everyone`}>
                        <p className="mb-3 text-sm text-stone-600">
                            Nothing more to do. To change the agreement, edit it and publish a new version; the signed
                            version stays in force until everyone signs the new one.
                        </p>
                        <LinkButton href={`/agreements/${id}/signatures`}>See the signatures and download →</LinkButton>
                    </Card>
                </div>
            )}

            {published.length > 0 && !pending && signed_version !== published[0].number && (
                <div className="mb-6">
                    <Card title={`Version ${published[0].number} is published. What next?`}>
                        {signed_version && signed_version !== published[0].number && (
                            <p className="mb-3 text-sm text-amber-950">
                                Version {signed_version} is still the signed agreement. {published[0].number} replaces
                                it only once everyone signs {published[0].number}; if they don&apos;t, {signed_version}{' '}
                                stays in force.
                            </p>
                        )}
                        <div className="flex flex-wrap items-center gap-3">
                            <LinkButton href={`/agreements/${id}/signatures`}>Send for signature →</LinkButton>
                            <LinkButton href={`/agreements/${id}/review-invitations`} variant="secondary">
                                Ask the other side to review first
                            </LinkButton>
                        </div>
                    </Card>
                </div>
            )}

            {pending ? (
                <Card
                    title={
                        published.length === 0
                            ? 'Ready to publish version 1.0'
                            : `Ready to publish: what changed since ${pending.since ?? 'the last version'}`
                    }
                >
                    {current && (
                        <p className="mb-3 rounded-md bg-emerald-50 px-3 py-2 text-sm text-emerald-950 ring-1 ring-emerald-200">
                            This draft is word for word version {current.number}
                            {current.number === signed_version ? ', the signed agreement' : ''}. There&apos;s no need to
                            publish it again
                            {current.number === signed_version
                                ? `: ${signed_version} is still what everyone signed.`
                                : '.'}
                        </p>
                    )}
                    {signed_version && (
                        <p className="mb-3 rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-950 ring-1 ring-amber-300">
                            Version {signed_version} is signed by everyone. Publishing makes a new version; it
                            doesn&apos;t change the signed agreement until everyone signs the new one.
                        </p>
                    )}
                    {published.length === 0 ? (
                        <p className="mb-3 text-sm text-stone-600">
                            This will be the first version the other side sees. After publishing, you can send it for
                            signature or ask them to review it.
                        </p>
                    ) : (
                        <>
                            <p className="mb-3 text-sm text-stone-600">
                                {pending.changes.length} section{pending.changes.length === 1 ? '' : 's'} changed since{' '}
                                {pending.since}.
                            </p>
                            <NetChanges changes={pending.changes} />
                        </>
                    )}
                    <Form
                        action={`/agreements/${id}/versions`}
                        method="post"
                        className="mt-4 flex flex-wrap items-center gap-4"
                    >
                        {({ processing }) => (
                            <>
                                {published.length > 0 && (
                                    <fieldset className="space-y-1 text-sm">
                                        <legend className="sr-only">Size of change</legend>
                                        <label className="flex items-start gap-2">
                                            <input
                                                type="radio"
                                                name="bump"
                                                value="minor"
                                                defaultChecked
                                                className="mt-1"
                                            />
                                            <span>
                                                <span className="font-medium">Minor</span>{' '}
                                                <span className="text-stone-500">
                                                    (1.1, 1.2…): a step in the same negotiation, such as accepting their
                                                    suggestions.
                                                </span>
                                            </span>
                                        </label>
                                        <label className="flex items-start gap-2">
                                            <input type="radio" name="bump" value="major" className="mt-1" />
                                            <span>
                                                <span className="font-medium">Major</span>{' '}
                                                <span className="text-stone-500">
                                                    (2.0): a new baseline, such as a new deal or a fresh round of terms.
                                                    Later versions can be compared with it at a glance.
                                                </span>
                                            </span>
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
            ) : published.length > 0 ? null : (
                <Card title="Nothing to publish" muted>
                    <p className="text-sm text-stone-600">
                        {published.length === 0
                            ? 'There are no drafts yet.'
                            : 'No drafts since the last published version, or they add up to no change.'}
                    </p>
                </Card>
            )}

            <h2 className="mt-10 mb-3 text-lg font-semibold">Published</h2>
            {published.length > 1 && (
                <div className="mb-4">
                    <Card
                        title={
                            comparison
                                ? `Everything that changed from ${comparison.from} to ${comparison.to}`
                                : `Compare ${published[0].number} with an earlier version`
                        }
                        action={
                            <label className="flex items-center gap-2 text-sm">
                                Compare with
                                <select
                                    value={comparison?.from ?? ''}
                                    onChange={(event) =>
                                        router.get(
                                            `/agreements/${id}/versions`,
                                            event.target.value ? { compare: event.target.value } : {},
                                            { preserveScroll: true },
                                        )
                                    }
                                    className="rounded border border-stone-300 px-2 py-1"
                                >
                                    <option value="">choose…</option>
                                    {published.slice(1).map((publication) => (
                                        <option key={publication.number} value={publication.number}>
                                            {publication.number}
                                            {publication.major ? ' (major)' : ''}
                                        </option>
                                    ))}
                                </select>
                            </label>
                        }
                    >
                        {comparison ? (
                            <NetChanges changes={comparison.changes} />
                        ) : (
                            <p className="text-sm text-stone-600">
                                Pick a version to see everything that changed since then, in one list.
                            </p>
                        )}
                    </Card>
                </div>
            )}
            {published.length === 0 && <p className="text-sm text-stone-500">Nothing published yet.</p>}
            <ol className="space-y-4">
                {published.map((publication) => (
                    <li key={publication.number}>
                        <Card
                            title={
                                <span className="flex flex-wrap items-center gap-2">
                                    <Badge tone="info">{publication.number}</Badge>
                                    {publication.major && publication.number !== '1.0' && <Badge>Major</Badge>}
                                    <span className="font-normal text-stone-500">
                                        {publication.published_by ?? 'Someone'} · {when(publication.published_at)}
                                        {publication.collapsed_count > 0 &&
                                            ` · from ${publication.collapsed_count} saved draft${publication.collapsed_count === 1 ? '' : 's'}`}
                                    </span>
                                    {publication.number === signed_version && (
                                        <Badge tone="info">✓ Signed by everyone</Badge>
                                    )}
                                    {publication === current && <Badge>Current text</Badge>}
                                </span>
                            }
                            action={
                                publication !== current &&
                                current_version_id && (
                                    <RollBack agreement={id} base={current_version_id} publication={publication} />
                                )
                            }
                        >
                            <p className="mb-2 text-sm text-stone-600">
                                {publication.previous
                                    ? `Since ${publication.previous}: ${publication.changes.length} section${publication.changes.length === 1 ? '' : 's'} changed.`
                                    : 'The first published version.'}
                            </p>
                            {publication.previous && <NetChanges changes={publication.changes} />}
                            <p className="mt-2 flex flex-wrap items-baseline justify-between gap-x-4 font-mono text-[11px] break-all text-stone-400">
                                <span>sha256 {publication.content_hash}</span>
                                <a
                                    href={`/agreements/${id}/versions/${publication.version_id}/printout`}
                                    className="font-sans text-sm text-stone-600 underline hover:text-stone-900"
                                >
                                    Printout and PDF
                                </a>
                            </p>
                        </Card>
                    </li>
                ))}
            </ol>
        </Page>
    );
}

/**
 * (ai) Rolls the whole agreement back to a published version. Nothing is lost: it is saved as a new draft, the
 * versions in between stay in the history, and readers see it only once it is published again.
 */
function RollBack({ agreement, base, publication }: { agreement: string; base: string; publication: Publication }) {
    return (
        <Form action={`/agreements/${agreement}/restores`} method="post" options={{ preserveScroll: true }}>
            {({ processing }) => (
                <>
                    <input type="hidden" name="base_version_id" value={base} />
                    <input type="hidden" name="from_version_id" value={publication.version_id} />
                    <Button
                        type="submit"
                        variant="secondary"
                        disabled={processing}
                        onClick={(event) => {
                            if (
                                !window.confirm(
                                    `Bring back version ${publication.number}'s text as a new draft? Your current text stays in the history, and nothing changes for anyone until you publish.`,
                                )
                            )
                                event.preventDefault();
                        }}
                        title={`Saves version ${publication.number}'s text as a new draft; publish it to make it official`}
                    >
                        Roll back to {publication.number}
                    </Button>
                </>
            )}
        </Form>
    );
}
