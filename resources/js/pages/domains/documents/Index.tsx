import { Form, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import {
    Badge,
    Button,
    Card,
    CheckCopyLink,
    LinkButton,
    Modal,
    ModalButtons,
    MoreMenu,
    Page,
    Table,
    TextField,
} from '../../../ui';
import type { SharedProps } from '../../../ui';
import { ExplainerCarousel } from '../../../explainers/ExplainerCarousel';

interface Agreement {
    id: string;
    title: string;
    version: string;
    content_hash: string;
    published: string | null;
}

type SigningState = 'open' | 'completed' | 'declined';

interface ToSign {
    signer_id: string;
    document_id: string;
    title: string;
    version: string;
    party: string;
    sent_by: string;
    sent_by_organization: string | null;
}

interface ToReview {
    invitation_id: string;
    document_id: string;
    title: string;
    version: string;
    sent_by: string;
}

interface Shared {
    title: string;
    version: string;
    sent_by: string;
    state: string;
    link: string;
    at: string;
}

const signingBadge: Record<SigningState, { tone: 'neutral' | 'info' | 'blocker'; label: string }> = {
    open: { tone: 'info', label: 'Out for signature' },
    completed: { tone: 'neutral', label: '✓ Signed' },
    declined: { tone: 'blocker', label: 'Declined' },
};

export default function AgreementsIndex({
    agreements,
    archived,
    signatures,
    to_sign,
    to_review,
    shared,
}: {
    agreements: Agreement[];
    archived: Agreement[];
    /** (ai) Each agreement's newest signature request, by agreement id (withdrawn ones left out). */
    signatures: Record<string, { state: SigningState; version: string; title: string }>;
    /** (ai) Agreements waiting for the viewer's own signature, on any team. */
    to_sign: ToSign[];
    to_review: ToReview[];
    shared: Shared[];
}) {
    const { current_team } = usePage<SharedProps>().props;
    const [renaming, setRenaming] = useState<Agreement | null>(null);
    const [archiving, setArchiving] = useState<Agreement | null>(null);
    const [showArchived, setShowArchived] = useState(false);
    // (ai) Something already listed as waiting for your signature isn't listed again under "Shared with you".
    const waiting = new Set([
        ...to_sign.map((each) => `/signatures/${each.signer_id}`),
        ...to_review.map((each) => `/review-requests/${each.invitation_id}`),
    ]);
    const sharedOnly = shared.filter((each) => !waiting.has(each.link));
    // (ai) A review whose agreement has since been sent for signature: signing is what's asked now.
    const nowToSign = new Set(to_sign.map((each) => each.document_id));
    // (ai) Someone who came only to sign or review gets a one-line offer, not the first-agreement pitch.
    const actions = (agreement: Agreement) => (
        <>
            <Link href={`/agreements/${agreement.id}/edit`} className="font-medium underline">
                Edit
            </Link>
            <Link href={`/agreements/${agreement.id}/versions`} className="underline">
                Versions
            </Link>
            <Link href={`/agreements/${agreement.id}/signatures`} className="underline">
                Signatures
            </Link>
            <MoreMenu>
                <Link href={`/agreements/${agreement.id}/suggestions`}>Suggestions</Link>
                <Link href={`/agreements/${agreement.id}/reviews`}>AI reviews</Link>
                <button type="button" onClick={() => setRenaming(agreement)}>
                    Rename
                </button>
                <button type="button" onClick={() => setArchiving(agreement)}>
                    Archive
                </button>
            </MoreMenu>
        </>
    );
    const visitor = archived.length === 0 && to_sign.length + to_review.length + shared.length > 0;

    return (
        <Page
            eyebrow={current_team?.name}
            title="Agreements"
            aside={agreements.length + archived.length > 0 && <LinkButton href="/templates">New agreement</LinkButton>}
        >
            {to_sign.length > 0 && (
                <div className="mb-6">
                    <Card title="Waiting for your signature">
                        <ul className="divide-y divide-stone-200">
                            {to_sign.map((each) => (
                                <li
                                    key={each.signer_id}
                                    className="flex flex-wrap items-center justify-between gap-3 py-2 text-sm"
                                >
                                    <span>
                                        <span className="font-medium">{each.title}</span>{' '}
                                        <span className="text-stone-500">
                                            · from {each.sent_by}
                                            {each.sent_by_organization ? ` at ${each.sent_by_organization}` : ''} ·
                                            version {each.version}
                                            {each.party ? ` · you sign for ${each.party}` : ''}
                                        </span>
                                    </span>
                                    <LinkButton href={`/signatures/${each.signer_id}`}>Read and sign</LinkButton>
                                </li>
                            ))}
                        </ul>
                    </Card>
                </div>
            )}
            {to_review.length > 0 && (
                <div className="mb-6">
                    <Card title="Waiting for your review">
                        <ul className="divide-y divide-stone-200">
                            {to_review.map((each) => (
                                <li
                                    key={each.invitation_id}
                                    className="flex flex-wrap items-center justify-between gap-3 py-2 text-sm"
                                >
                                    <span>
                                        <span className="font-medium">{each.title}</span>{' '}
                                        <span className="text-stone-500">
                                            · version {each.version} · from {each.sent_by}
                                        </span>
                                        {nowToSign.has(each.document_id) && (
                                            <span className="block text-amber-900">
                                                Now sent for signature too (above). Sign it if you&apos;re happy; answer
                                                this review only if something&apos;s still wrong.
                                            </span>
                                        )}
                                    </span>
                                    <LinkButton
                                        href={`/review-requests/${each.invitation_id}`}
                                        variant={nowToSign.has(each.document_id) ? 'secondary' : undefined}
                                    >
                                        Read and respond
                                    </LinkButton>
                                </li>
                            ))}
                        </ul>
                    </Card>
                </div>
            )}
            {sharedOnly.length > 0 && (
                <div className="mb-6">
                    <Card title="Shared with you">
                        <ul className="divide-y divide-stone-200">
                            {sharedOnly.map((each, index) => (
                                <li
                                    key={`${each.link}-${index}`}
                                    className="flex flex-wrap items-center justify-between gap-3 py-2 text-sm"
                                >
                                    <span>
                                        <span className="font-medium">{each.title}</span>{' '}
                                        <span className="text-stone-500">
                                            · version {each.version} · from {each.sent_by}
                                        </span>
                                        <span className="block text-stone-600">{each.state}</span>
                                    </span>
                                    <Link href={each.link} className="underline">
                                        Open
                                    </Link>
                                </li>
                            ))}
                        </ul>
                    </Card>
                </div>
            )}
            <div className="mb-6">
                <CheckCopyLink />
            </div>
            {agreements.length === 0 && archived.length > 0 ? (
                <p className="text-sm text-stone-600">
                    Nothing active: your agreements are archived below. Start a new one with New agreement, or restore
                    one.
                </p>
            ) : agreements.length === 0 && visitor ? (
                <p className="text-sm text-stone-600">
                    Want to write an agreement of your own?{' '}
                    <Link href="/templates" className="underline">
                        Choose a template, or start blank
                    </Link>
                    .
                </p>
            ) : agreements.length === 0 ? (
                <>
                    <ExplainerCarousel />
                    <Card title="Start your first agreement">
                        <p className="mb-4 max-w-xl text-sm text-stone-600">
                            Start from an open-source standard agreement written by lawyers (a mutual NDA, a cloud
                            service agreement, an AI addendum…). You fill in its Cover Page (names, dates, the details)
                            and add any Changes you need; the standard wording itself stays as published. Then publish
                            and send it for signature. Or start from a blank page and write your own.
                        </p>
                        <LinkButton href="/templates">Choose a template, or start blank</LinkButton>
                    </Card>
                </>
            ) : (
                <Table head={['Title', 'Published', '']}>
                    {agreements.map((agreement) => (
                        <tr key={agreement.id}>
                            <td className="px-3 py-2 font-medium">
                                {agreement.title}
                                {signatures[agreement.id] && (
                                    <span className="ml-2 align-middle">
                                        <Badge tone={signingBadge[signatures[agreement.id].state].tone}>
                                            {signingBadge[signatures[agreement.id].state].label}{' '}
                                            {signatures[agreement.id].version}
                                        </Badge>
                                        {signatures[agreement.id].title !== agreement.title && (
                                            <span className="ml-2 text-xs font-normal text-stone-500">
                                                sent as “{signatures[agreement.id].title}”
                                            </span>
                                        )}
                                    </span>
                                )}
                                {/* (ai) On a phone the actions sit under the title: a column beside it didn't fit. */}
                                {/* (ai) Each action is at least 44px tall to tap; the menu button inside MoreMenu too. */}
                                <span className="mt-1 flex flex-wrap items-center gap-x-4 text-sm font-normal sm:hidden [&_a]:inline-flex [&_a]:min-h-11 [&_a]:items-center [&_button]:min-h-11">
                                    {actions(agreement)}
                                </span>
                            </td>
                            <td className="px-3 py-2 tabular-nums">
                                {agreement.published ?? '—'}
                                {agreement.published !== null && agreement.version !== `${agreement.published}.0` && (
                                    <span className="block text-xs text-stone-500">+ unpublished changes</span>
                                )}
                                {agreement.published === null && (
                                    <span className="block text-xs text-stone-500">draft only</span>
                                )}
                            </td>
                            <td className="hidden space-x-4 px-3 py-2 text-right whitespace-nowrap sm:table-cell">
                                {actions(agreement)}
                            </td>
                        </tr>
                    ))}
                </Table>
            )}

            {archived.length > 0 && (
                <section className="mt-8">
                    <button
                        type="button"
                        aria-expanded={showArchived}
                        onClick={() => setShowArchived(!showArchived)}
                        className="text-sm font-medium text-stone-600 hover:text-stone-900"
                    >
                        {showArchived ? '▾' : '▸'} Archived ({archived.length})
                    </button>
                    {showArchived && (
                        <div className="mt-3">
                            <Table head={['Title', 'Published', '']}>
                                {archived.map((agreement) => (
                                    <tr key={agreement.id} className="text-stone-500">
                                        <td className="px-3 py-2">{agreement.title}</td>
                                        <td className="px-3 py-2 tabular-nums">
                                            {agreement.published ?? '—'}
                                            {agreement.published !== null &&
                                                agreement.version !== `${agreement.published}.0` && (
                                                    <span className="block text-xs">+ unpublished changes</span>
                                                )}
                                            {agreement.published === null && (
                                                <span className="block text-xs">draft only</span>
                                            )}
                                        </td>
                                        <td className="px-3 py-2 text-right">
                                            <button
                                                type="button"
                                                onClick={() =>
                                                    router.delete(`/agreements/${agreement.id}/archive`, {
                                                        preserveScroll: true,
                                                    })
                                                }
                                                className="text-stone-700 underline hover:text-stone-900"
                                            >
                                                Restore
                                            </button>
                                        </td>
                                    </tr>
                                ))}
                            </Table>
                        </div>
                    )}
                </section>
            )}

            <Modal open={renaming !== null} onClose={() => setRenaming(null)} title="Rename agreement">
                {renaming && (
                    <Form
                        action={`/agreements/${renaming.id}`}
                        method="put"
                        onSuccess={() => setRenaming(null)}
                        className="space-y-4"
                    >
                        {({ errors, processing }) => (
                            <>
                                <TextField
                                    label="Name"
                                    name="name"
                                    defaultValue={renaming.title}
                                    required
                                    error={errors.name}
                                />
                                <p className="text-xs text-stone-500">
                                    The title line in its text changes too, saved as a draft like any edit.
                                </p>
                                <ModalButtons
                                    processing={processing}
                                    onCancel={() => setRenaming(null)}
                                    label="Rename"
                                />
                            </>
                        )}
                    </Form>
                )}
            </Modal>

            <Modal open={archiving !== null} onClose={() => setArchiving(null)} title="Archive this agreement?">
                {archiving && (
                    <div className="space-y-4 text-sm text-stone-700">
                        <p>
                            <span className="font-medium text-stone-900">{archiving.title}</span> will leave this list
                            and AI tools won&apos;t see it. Nothing is deleted: its versions and history stay, and you
                            can restore it from Archived.
                        </p>
                        {signatures[archiving.id]?.state === 'open' && (
                            <p className="rounded-md bg-amber-50 px-3 py-2 text-amber-950 ring-1 ring-amber-300">
                                It&apos;s out for signature (version {signatures[archiving.id].version}). Archiving
                                withdraws that request: the signing links stop working, and signers with an account are
                                told. Restoring it later doesn&apos;t send it again.
                            </p>
                        )}
                        <div className="flex justify-end gap-2">
                            <Button variant="secondary" onClick={() => setArchiving(null)}>
                                Cancel
                            </Button>
                            <Button
                                onClick={() =>
                                    router.post(
                                        `/agreements/${archiving.id}/archive`,
                                        {},
                                        { onSuccess: () => setArchiving(null) },
                                    )
                                }
                            >
                                Archive
                            </Button>
                        </div>
                    </div>
                )}
            </Modal>
        </Page>
    );
}
