import { Form, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import { Badge, BlankFields, Button, Card, ConfirmModal, LinkButton, Page, Radio, Select, TextArea } from '../../../ui';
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
    /** (ai) The publisher's note on what changed and why. */
    note: string | null;
}

interface Props {
    /** (ai) The newest version everyone signed, if any. */
    signed_version: string | null;
    /** (ai) Cover Page fields still blank in the newest draft. */
    blank_fields: string[];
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
    /** (ai) For a copy: the previous agreement's title and the version copied. */
    source?: [string, string] | null;
}

/**
 * (ai) An agreement's versions. Authors make as many drafts as they like; publishing collapses them into one
 * version that readers see, described only by its net change, section by section.
 */
export default function Versions({ publications, signed_version, blank_fields, source }: Props) {
    const [blankOk, setBlankOk] = useState(false);
    const { id, title, pending, published, current_version_id, current_content_hash, comparison } = publications;
    // (ai) The newest published version whose text the agreement reads as right now, if any.
    const current = published.find((publication) => publication.content_hash === current_content_hash);

    return (
        <Page eyebrow="Versions" title={title}>
            <p className="mb-6 text-sm">
                <Link href={`/agreements/${id}/edit`} className="underline">
                    Back to editor
                </Link>
                {source && (
                    <>
                        {' · '}
                        <Link href={`/agreements/${id}/comparison`} className="underline">
                            Compare with the previous agreement, “{source[0]}” {source[1]}
                        </Link>
                    </>
                )}
            </p>

            {published.length > 0 && !pending && signed_version === published[0].number && (
                <div className="mb-6">
                    <Card title={`Version ${signed_version} is signed`}>
                        <p className="mb-3 text-sm text-ink-2">
                            To amend it, edit the agreement and publish a new version. Version {signed_version} remains
                            in effect until the new version is signed.
                        </p>
                        <LinkButton href={`/agreements/${id}/signatures`}>Signatures and downloads</LinkButton>
                    </Card>
                </div>
            )}

            {published.length > 0 && !pending && signed_version !== published[0].number && (
                <div className="mb-6">
                    <Card title={`Version ${published[0].number} published`}>
                        {signed_version && signed_version !== published[0].number && (
                            <p className="mb-3 text-sm text-warning-ink">
                                Version {signed_version} remains the signed agreement until version{' '}
                                {published[0].number} is signed by all parties.
                            </p>
                        )}
                        <div className="flex flex-wrap items-center gap-3">
                            <LinkButton href={`/agreements/${id}/signatures`}>Send for signature</LinkButton>
                            <LinkButton href={`/agreements/${id}/review-invitations`} variant="secondary">
                                Request review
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
                        <p className="mb-3 rounded-md bg-success-soft px-3 py-2 text-sm text-success-ink ring-1 ring-success-line">
                            This draft is identical to version {current.number}
                            {current.number === signed_version ? ', the signed version' : ''}. It does not need to be
                            published again.
                        </p>
                    )}
                    {signed_version && (
                        <p className="mb-3 rounded-md bg-warning-soft px-3 py-2 text-sm text-warning-ink ring-1 ring-warning-line">
                            Version {signed_version} is signed. Publishing creates a new version; version{' '}
                            {signed_version} remains in effect until the new version is signed.
                        </p>
                    )}
                    {published.length === 0 ? (
                        <p className="mb-3 text-sm text-ink-2">
                            Once published, version 1.0 can be sent for signature or review.
                        </p>
                    ) : (
                        <>
                            <p className="mb-3 text-sm text-ink-2">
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
                        {({ processing, errors }) => (
                            <>
                                <div className="w-full max-w-2xl">
                                    <TextArea
                                        label="Note on this version (optional)"
                                        name="note"
                                        rows={2}
                                        maxLength={1000}
                                        error={errors.note}
                                        hint="What changed and why. Reviewers and signers see it with the changes; it is not part of the agreement's text."
                                    />
                                </div>
                                {published.length > 0 && (
                                    <fieldset className="space-y-1 text-sm">
                                        <legend className="sr-only">Size of change</legend>
                                        <Radio
                                            name="bump"
                                            value="minor"
                                            defaultChecked
                                            label={<span className="font-medium">Minor</span>}
                                            hint="(1.1, 1.2…): incremental changes, such as accepted suggestions."
                                        />
                                        <Radio
                                            name="bump"
                                            value="major"
                                            label={<span className="font-medium">Major</span>}
                                            hint="(2.0): a new baseline, such as new deal terms."
                                        />
                                    </fieldset>
                                )}
                                {published.length === 0 && <input type="hidden" name="bump" value="minor" />}
                                {blank_fields.length > 0 && (
                                    <BlankFields fields={blank_fields} confirmed={blankOk} onConfirm={setBlankOk} />
                                )}
                                <Button
                                    type="submit"
                                    processing={processing}
                                    disabled={blank_fields.length > 0 && !blankOk}
                                >
                                    Publish {published.length === 0 ? '1.0' : ''}
                                </Button>
                            </>
                        )}
                    </Form>
                </Card>
            ) : published.length > 0 ? null : (
                <Card title="Nothing to publish" muted>
                    <p className="text-sm text-ink-2">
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
                            <span className="flex items-center gap-2 text-sm">
                                Compare with
                                <Select
                                    label="Compare with"
                                    labelHidden
                                    compact
                                    value={comparison?.from ?? ''}
                                    onChange={(event) =>
                                        router.get(
                                            `/agreements/${id}/versions`,
                                            event.target.value ? { compare: event.target.value } : {},
                                            { preserveScroll: true },
                                        )
                                    }
                                >
                                    <option value="">choose…</option>
                                    {published.slice(1).map((publication) => (
                                        <option key={publication.number} value={publication.number}>
                                            {publication.number}
                                            {publication.major ? ' (major)' : ''}
                                        </option>
                                    ))}
                                </Select>
                            </span>
                        }
                    >
                        {comparison ? (
                            <NetChanges changes={comparison.changes} />
                        ) : (
                            <p className="text-sm text-ink-2">
                                Pick a version to see everything that changed since then, in one list.
                            </p>
                        )}
                    </Card>
                </div>
            )}
            {published.length === 0 && <p className="text-sm text-ink-3">Nothing published yet.</p>}
            <ol className="space-y-4">
                {published.map((publication) => (
                    <li key={publication.number}>
                        <Card
                            level={3}
                            title={
                                <span className="flex flex-wrap items-center gap-2">
                                    <Badge tone="info">{publication.number}</Badge>
                                    {publication.major && publication.number !== '1.0' && <Badge>Major</Badge>}
                                    <span className="font-normal text-ink-3">
                                        {publication.published_by ?? 'Someone'} · {when(publication.published_at)}
                                    </span>
                                    {publication.number === signed_version && <Badge tone="info">Signed</Badge>}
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
                            <p className="mb-2 text-sm text-ink-2">
                                {publication.previous
                                    ? `Since ${publication.previous}: ${publication.changes.length} section${publication.changes.length === 1 ? '' : 's'} changed.`
                                    : null}
                            </p>
                            {publication.note && (
                                <p className="mb-2 border-l-2 border-line pl-3 text-sm">
                                    <span className="font-medium">Note:</span>{' '}
                                    <span className="whitespace-pre-wrap">{publication.note}</span>
                                </p>
                            )}
                            {publication.previous && <NetChanges changes={publication.changes} />}
                            <p className="mt-2 flex flex-wrap items-baseline justify-between gap-x-4 font-mono text-xs break-all text-ink-3">
                                <span>sha256 {publication.content_hash}</span>
                                <a
                                    href={`/agreements/${id}/versions/${publication.version_id}/printout`}
                                    className="font-sans text-sm text-ink-2 underline hover:text-ink"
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
    const [asking, setAsking] = useState(false);
    const [processing, setProcessing] = useState(false);
    const roll = () => {
        setAsking(false);
        setProcessing(true);
        router.post(
            `/agreements/${agreement}/restores`,
            { base_version_id: base, from_version_id: publication.version_id },
            { preserveScroll: true, onFinish: () => setProcessing(false) },
        );
    };

    return (
        <>
            <Button
                variant="secondary"
                disabled={processing}
                onClick={() => setAsking(true)}
                title={`Saves version ${publication.number}'s text as a new draft; publish it to make it official`}
            >
                Roll back to {publication.number}…
            </Button>
            <ConfirmModal
                open={asking}
                title={`Roll back to version ${publication.number}?`}
                confirm={`Roll back to ${publication.number}`}
                onCancel={() => setAsking(false)}
                onConfirm={roll}
            >
                Version {publication.number}&apos;s text becomes a new draft. Your current text stays in the history,
                and nothing changes for anyone until you publish.
            </ConfirmModal>
        </>
    );
}
