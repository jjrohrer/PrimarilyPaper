import { Link, usePage } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import { Button, Card, LinkButton, MenuItem, MoreMenu, Page, TextButton } from '../../../ui';
import type { EngagementRef, SharedProps } from '../../../ui';
import { ExplainerCarousel } from '../../../explainers/ExplainerCarousel';
import {
    AgreementList,
    ArchivedAgreements,
    EngagementNameModal,
    ImportModal,
    type Agreement,
    type Signatures,
} from './AgreementList';

interface ToSign {
    signer_id: string;
    document_id: string;
    title: string;
    version: string;
    party: string;
    sent_by: string;
    sent_by_organization: string | null;
    sent_by_me: boolean;
}

interface ToReview {
    invitation_id: string;
    document_id: string;
    title: string;
    version: string;
    sent_by: string;
    advisor: boolean;
}

interface Shared {
    document_id: string;
    title: string;
    version: string;
    sent_by: string;
    state: string;
    link: string;
    at: string;
}

export default function AgreementsIndex({
    agreements,
    archived,
    signatures,
    engagements,
    imported,
    to_sign,
    to_review,
    shared,
}: {
    agreements: Agreement[];
    archived: Agreement[];
    /** (ai) The team's engagements (clients, employees, contractors), by name. */
    engagements: EngagementRef[];
    /** (ai) Imported agreements, by id: whether the conversion has been checked against the original. */
    imported: Record<string, boolean>;
    /** (ai) Each agreement's newest signature request, by agreement id (withdrawn ones left out). */
    signatures: Signatures;
    /** (ai) Agreements waiting for the viewer's own signature, on any team. */
    to_sign: ToSign[];
    to_review: ToReview[];
    shared: Shared[];
}) {
    const { current_team } = usePage<SharedProps>().props;
    const [importing, setImporting] = useState(false);
    // (ai) Naming an engagement: a new one (no id) or renaming one.
    const [naming, setNaming] = useState<{ id?: string; name: string } | null>(null);
    // (ai) Something already listed as waiting for your signature isn't listed again under "Shared with you".
    const waiting = new Set([
        ...to_sign.map((each) => `/signatures/${each.signer_id}`),
        ...to_review.map((each) => `/review-requests/${each.invitation_id}`),
    ]);
    // (ai) A review whose agreement has since been sent for signature: signing is what's asked now.
    const nowToSign = new Set(to_sign.map((each) => each.document_id));
    // (ai) One row per agreement: one waiting for your signature isn't repeated under "Shared with you".
    const sharedOnly = shared.filter((each) => !waiting.has(each.link) && !nowToSign.has(each.document_id));
    // (ai) Someone who came only to sign or review gets a one-line offer, not the first-agreement pitch.
    const table = (list: Agreement[]) => (
        <AgreementList agreements={list} signatures={signatures} engagements={engagements} imported={imported} />
    );
    const visitor = archived.length === 0 && to_sign.length + to_review.length + shared.length > 0;

    return (
        <Page
            eyebrow={current_team?.name}
            title={engagements.length > 0 ? 'All agreements' : 'Agreements'}
            aside={
                // (ai) With no agreements yet, the empty-page card offers both instead.
                agreements.length + archived.length + engagements.length > 0 && (
                    <div className="flex flex-wrap justify-end gap-2">
                        <Button variant="secondary" onClick={() => setImporting(true)}>
                            Import a contract…
                        </Button>
                        <LinkButton href="/templates">New agreement</LinkButton>
                    </div>
                )
            }
        >
            {to_sign.length > 0 && (
                <div className="mb-6">
                    <Card title="Waiting for your signature">
                        <ul className="divide-y divide-line-soft">
                            {to_sign.map((each) => (
                                <li
                                    key={each.signer_id}
                                    className="flex flex-wrap items-center justify-between gap-3 py-2 text-sm"
                                >
                                    <span>
                                        <span className="font-medium">{each.title}</span>{' '}
                                        <span className="text-ink-3">
                                            ·{' '}
                                            {each.sent_by_me
                                                ? 'you sent this'
                                                : `from ${each.sent_by}${each.sent_by_organization ? ` at ${each.sent_by_organization}` : ''}`}{' '}
                                            · version {each.version}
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
                    <Card
                        title={
                            to_review.every((each) => each.advisor)
                                ? 'Waiting for your advice'
                                : 'Waiting for your review'
                        }
                    >
                        <ul className="divide-y divide-line-soft">
                            {to_review.map((each) => (
                                <li
                                    key={each.invitation_id}
                                    className="flex flex-wrap items-center justify-between gap-3 py-2 text-sm"
                                >
                                    <span>
                                        <span className="font-medium">{each.title}</span>{' '}
                                        <span className="text-ink-3">
                                            · version {each.version} · from {each.sent_by}
                                        </span>
                                        {nowToSign.has(each.document_id) && (
                                            <span className="block text-warning-ink">
                                                Also sent for signature (above). Respond to this review only if you have
                                                further changes.
                                            </span>
                                        )}
                                    </span>
                                    <LinkButton
                                        href={`/review-requests/${each.invitation_id}`}
                                        variant={nowToSign.has(each.document_id) ? 'secondary' : undefined}
                                    >
                                        {each.advisor ? 'Read and advise' : 'Read and respond'}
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
                        <ul className="divide-y divide-line-soft">
                            {sharedOnly.map((each, index) => (
                                <li
                                    key={`${each.link}-${index}`}
                                    className="flex flex-wrap items-center justify-between gap-3 py-2 text-sm"
                                >
                                    <span>
                                        <span className="font-medium">{each.title}</span>{' '}
                                        <span className="text-ink-3">
                                            · version {each.version} · from {each.sent_by}
                                        </span>
                                        <span className="block text-ink-2">{each.state}</span>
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
            {agreements.length === 0 && engagements.length === 0 && archived.length > 0 ? (
                <p className="text-sm text-ink-2">No active agreements. Archived agreements are listed below.</p>
            ) : agreements.length === 0 && engagements.length === 0 && visitor ? (
                <p className="text-sm text-ink-2">
                    No agreements of your own yet.{' '}
                    <Link href="/templates" className="underline">
                        New agreement
                    </Link>
                </p>
            ) : agreements.length === 0 && engagements.length === 0 ? (
                <>
                    <ExplainerCarousel />
                    <Card title="No agreements yet">
                        <p className="mb-4 max-w-xl text-sm text-ink-2">
                            Start from a standard template or a blank page, or import an existing contract.
                        </p>
                        <div className="flex flex-wrap gap-2">
                            <LinkButton href="/templates">New agreement</LinkButton>
                            <Button variant="secondary" onClick={() => setImporting(true)}>
                                Import a contract…
                            </Button>
                        </div>
                    </Card>
                </>
            ) : (
                <Engagements
                    agreements={agreements}
                    engagements={engagements}
                    table={table}
                    onNew={() => setNaming({ name: '' })}
                    onRename={(engagement) => setNaming(engagement)}
                />
            )}

            <ArchivedAgreements archived={archived} />

            <ImportModal open={importing} onClose={() => setImporting(false)} engagements={engagements} />

            <EngagementNameModal naming={naming} onClose={() => setNaming(null)} />
        </Page>
    );
}

/**
 * (ai) The agreements grouped by engagement, each engagement under its name (empty ones too, so a new one shows),
 * then the agreements in none ("Other agreements"). A team with no engagements sees one plain list.
 */
function Engagements({
    agreements,
    engagements,
    table,
    onNew,
    onRename,
}: {
    agreements: Agreement[];
    engagements: EngagementRef[];
    table: (list: Agreement[]) => ReactNode;
    onNew: () => void;
    onRename: (engagement: EngagementRef) => void;
}) {
    if (engagements.length === 0) {
        return (
            <>
                {table(agreements)}
                <p className="mt-3 text-sm text-ink-2">
                    <TextButton onClick={onNew}>New engagement…</TextButton>
                    <span className="text-ink-3"> · groups agreements by client, employee or contractor</span>
                </p>
            </>
        );
    }
    const unfiled = agreements.filter(
        (agreement) => !engagements.some((engagement) => engagement.id === agreement.engagement_id),
    );

    return (
        <div className="space-y-8">
            {engagements.map((engagement) => {
                const filed = agreements.filter((agreement) => agreement.engagement_id === engagement.id);
                return (
                    <section key={engagement.id} aria-labelledby={`engagement-${engagement.id}`}>
                        <div className="mb-2 flex items-center justify-between gap-3">
                            <h2 id={`engagement-${engagement.id}`} className="text-lg font-semibold">
                                <Link href={`/engagements/${engagement.id}`} className="underline">
                                    {engagement.name}
                                </Link>
                                <span className="ml-2 text-sm font-normal text-ink-3">
                                    {filed.length} {filed.length === 1 ? 'agreement' : 'agreements'}
                                </span>
                            </h2>
                            <MoreMenu>
                                <MenuItem onClick={() => onRename(engagement)}>Rename…</MenuItem>
                            </MoreMenu>
                        </div>
                        {filed.length > 0 ? table(filed) : <p className="text-sm text-ink-3">No agreements yet.</p>}
                    </section>
                );
            })}
            {unfiled.length > 0 && (
                <section aria-labelledby="engagement-none">
                    <h2 id="engagement-none" className="mb-2 text-lg font-semibold">
                        Other agreements
                    </h2>
                    {table(unfiled)}
                </section>
            )}
            <TextButton onClick={onNew}>New engagement…</TextButton>
        </div>
    );
}
