import { Form, Link, router, useForm, usePage } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import {
    Badge,
    Button,
    Card,
    FileDrop,
    LinkButton,
    MenuItem,
    Modal,
    ModalButtons,
    MoreMenu,
    Page,
    Select,
    Table,
    TextButton,
    TextField,
} from '../../../ui';
import type { SharedProps } from '../../../ui';
import { CopyModal } from '../../../editor/CopyModal';
import { ExplainerCarousel } from '../../../explainers/ExplainerCarousel';

interface Agreement {
    id: string;
    title: string;
    version: string;
    content_hash: string;
    published: string | null;
    engagement_id: string | null;
    /** (ai) For a copy: the agreement and version it started from. */
    copied_from: string | null;
}

interface Engagement {
    id: string;
    name: string;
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

const signingBadge: Record<SigningState, { tone: 'neutral' | 'info' | 'success' | 'blocker'; label: string }> = {
    open: { tone: 'info', label: 'Out for signature' },
    completed: { tone: 'success', label: '✓ Signed' },
    declined: { tone: 'blocker', label: 'Declined' },
};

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
    engagements: Engagement[];
    /** (ai) Imported agreements, by id: whether the conversion has been checked against the original. */
    imported: Record<string, boolean>;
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
    const [importing, setImporting] = useState(false);
    const [moving, setMoving] = useState<Agreement | null>(null);
    const [copying, setCopying] = useState<Agreement | null>(null);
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
                <MenuItem onClick={() => setRenaming(agreement)}>Rename</MenuItem>
                <MenuItem onClick={() => setMoving(agreement)}>Move to engagement…</MenuItem>
                <MenuItem onClick={() => setCopying(agreement)}>Start a new agreement from this…</MenuItem>
                <MenuItem onClick={() => setArchiving(agreement)}>Archive</MenuItem>
            </MoreMenu>
        </>
    );
    const table = (list: Agreement[]) => (
        <Table head={['Title', 'Published', '']}>
            {list.map((agreement) => (
                <tr key={agreement.id}>
                    <td className="px-3 py-2 font-medium">
                        {agreement.title}
                        <Provenance agreement={agreement} imported={imported} />
                        {signatures[agreement.id] && (
                            <span className="ml-2 align-middle">
                                <Badge tone={signingBadge[signatures[agreement.id].state].tone}>
                                    {signingBadge[signatures[agreement.id].state].label}{' '}
                                    {signatures[agreement.id].version}
                                </Badge>
                                {signatures[agreement.id].title !== agreement.title && (
                                    <span className="ml-2 text-xs font-normal text-ink-3">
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
                            <span className="block text-xs text-ink-3">+ unpublished changes</span>
                        )}
                        {agreement.published === null && <span className="block text-xs text-ink-3">draft only</span>}
                    </td>
                    <td className="hidden space-x-4 px-3 py-2 text-right whitespace-nowrap sm:table-cell">
                        {actions(agreement)}
                    </td>
                </tr>
            ))}
        </Table>
    );
    const visitor = archived.length === 0 && to_sign.length + to_review.length + shared.length > 0;

    return (
        <Page
            eyebrow={current_team?.name}
            title="Agreements"
            aside={
                // (ai) With no agreements yet, the empty-page card offers both instead.
                agreements.length + archived.length > 0 && (
                    <div className="flex flex-wrap justify-end gap-2">
                        <Button variant="secondary" onClick={() => setImporting(true)}>
                            Import a contract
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
            {agreements.length === 0 && archived.length > 0 ? (
                <p className="text-sm text-ink-2">No active agreements. Archived agreements are listed below.</p>
            ) : agreements.length === 0 && visitor ? (
                <p className="text-sm text-ink-2">
                    No agreements of your own yet.{' '}
                    <Link href="/templates" className="underline">
                        New agreement
                    </Link>
                </p>
            ) : agreements.length === 0 ? (
                <>
                    <ExplainerCarousel />
                    <Card title="No agreements yet">
                        <p className="mb-4 max-w-xl text-sm text-ink-2">
                            Start from a standard template or a blank page, or import an existing contract.
                        </p>
                        <div className="flex flex-wrap gap-2">
                            <LinkButton href="/templates">New agreement</LinkButton>
                            <Button variant="secondary" onClick={() => setImporting(true)}>
                                Import a contract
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

            {archived.length > 0 && (
                <section className="mt-8">
                    <Button
                        variant="quiet"
                        aria-expanded={showArchived}
                        onClick={() => setShowArchived(!showArchived)}
                        className="-ml-3"
                    >
                        <span aria-hidden>{showArchived ? '▾' : '▸'}</span> Archived ({archived.length})
                    </Button>
                    {showArchived && (
                        <div className="mt-3">
                            <Table head={['Title', 'Published', '']}>
                                {archived.map((agreement) => (
                                    <tr key={agreement.id} className="text-ink-3">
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
                                            <TextButton
                                                onClick={() =>
                                                    router.delete(`/agreements/${agreement.id}/archive`, {
                                                        preserveScroll: true,
                                                    })
                                                }
                                                className="text-ink-2"
                                            >
                                                Restore
                                            </TextButton>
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
                                <p className="text-xs text-ink-3">
                                    Also updates the title in the agreement text, as a new draft.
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
                    <div className="space-y-4 text-sm text-ink-2">
                        <p>
                            <span className="font-medium text-ink">{archiving.title}</span> will be removed from this
                            list and hidden from connected AI tools. Versions and history are kept, and it can be
                            restored from Archived.
                        </p>
                        {signatures[archiving.id]?.state === 'open' && (
                            <p className="rounded-md bg-warning-soft px-3 py-2 text-warning-ink ring-1 ring-warning-line">
                                Version {signatures[archiving.id].version} is out for signature. Archiving withdraws the
                                request and disables the signing links; signers with an account are notified. Restoring
                                the agreement does not resend it.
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

            <CopyModal agreement={copying} open={copying !== null} onClose={() => setCopying(null)} />

            <ImportModal open={importing} onClose={() => setImporting(false)} engagements={engagements} />

            <Modal open={moving !== null} onClose={() => setMoving(null)} title="Move to engagement">
                {moving && (
                    <Form
                        action={`/agreements/${moving.id}/engagement`}
                        method="put"
                        onSuccess={() => setMoving(null)}
                        className="space-y-4"
                    >
                        {({ errors, processing }) => (
                            <>
                                <p className="text-sm text-ink-2">{moving.title}</p>
                                <EngagementPicker
                                    engagements={engagements}
                                    initial={moving.engagement_id ?? ''}
                                    errors={errors}
                                />
                                <ModalButtons processing={processing} onCancel={() => setMoving(null)} label="Move" />
                            </>
                        )}
                    </Form>
                )}
            </Modal>

            <Modal
                open={naming !== null}
                onClose={() => setNaming(null)}
                title={naming?.id ? 'Rename engagement' : 'New engagement'}
            >
                {naming && (
                    <Form
                        action={naming.id ? `/engagements/${naming.id}` : '/engagements'}
                        method={naming.id ? 'put' : 'post'}
                        onSuccess={() => setNaming(null)}
                        className="space-y-4"
                    >
                        {({ errors, processing }) => (
                            <>
                                <TextField
                                    label="Name"
                                    name="name"
                                    defaultValue={naming.name}
                                    hint="The client, employee or contractor."
                                    required
                                    error={errors.name}
                                />
                                <ModalButtons
                                    processing={processing}
                                    onCancel={() => setNaming(null)}
                                    label={naming.id ? 'Rename' : 'Create'}
                                />
                            </>
                        )}
                    </Form>
                )}
            </Modal>
        </Page>
    );
}

/** (ai) Where an agreement came from: an imported original (checked or not), or a copy of a previous agreement. */
function Provenance({ agreement, imported }: { agreement: Agreement; imported: Record<string, boolean> }) {
    const label =
        agreement.id in imported
            ? imported[agreement.id]
                ? 'Original · checked'
                : 'Imported · not yet checked'
            : agreement.copied_from
              ? `From ${agreement.copied_from}`
              : null;
    if (!label) return null;
    return <span className="block text-xs font-normal text-ink-3">{label}</span>;
}

/**
 * (ai) The agreements grouped by engagement, each engagement under its name (empty ones too, so a new one shows),
 * then the agreements in none. A team with no engagements sees one plain list.
 */
function Engagements({
    agreements,
    engagements,
    table,
    onNew,
    onRename,
}: {
    agreements: Agreement[];
    engagements: Engagement[];
    table: (list: Agreement[]) => ReactNode;
    onNew: () => void;
    onRename: (engagement: Engagement) => void;
}) {
    if (engagements.length === 0) {
        return (
            <>
                {table(agreements)}
                <p className="mt-3 text-sm text-ink-2">
                    <TextButton onClick={onNew}>New engagement</TextButton>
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
                                {engagement.name}
                                <span className="ml-2 text-sm font-normal text-ink-3">
                                    {filed.length} {filed.length === 1 ? 'agreement' : 'agreements'}
                                </span>
                            </h2>
                            <MoreMenu>
                                <MenuItem onClick={() => onRename(engagement)}>Rename</MenuItem>
                            </MoreMenu>
                        </div>
                        {filed.length > 0 ? (
                            table(filed)
                        ) : (
                            <p className="text-sm text-ink-3">No agreements yet. Import one, or move one here.</p>
                        )}
                    </section>
                );
            })}
            {unfiled.length > 0 && (
                <section aria-labelledby="engagement-none">
                    <h2 id="engagement-none" className="mb-2 text-lg font-semibold">
                        Not in an engagement
                    </h2>
                    {table(unfiled)}
                </section>
            )}
            <TextButton onClick={onNew}>New engagement</TextButton>
        </div>
    );
}

/** (ai) Choose an engagement, none, or name a new one, for a form that posts `engagement` and `new_engagement`. */
function EngagementPicker({
    engagements,
    initial,
    value,
    onChange,
    errors,
}: {
    engagements: Engagement[];
    initial?: string;
    value?: string;
    onChange?: (field: 'engagement' | 'new_engagement', value: string) => void;
    errors: Record<string, string | undefined>;
}) {
    const [chosen, setChosen] = useState(initial ?? value ?? '');
    return (
        <div className="space-y-3">
            <Select
                label="Engagement"
                hint="The client, employee or contractor it's with."
                name="engagement"
                value={chosen}
                onChange={(event) => {
                    setChosen(event.target.value);
                    onChange?.('engagement', event.target.value);
                }}
                error={errors.engagement}
            >
                <option value="">None</option>
                {engagements.map((engagement) => (
                    <option key={engagement.id} value={engagement.id}>
                        {engagement.name}
                    </option>
                ))}
                <option value="new">New engagement…</option>
            </Select>
            {chosen === 'new' && (
                <TextField
                    label="New engagement name"
                    name="new_engagement"
                    required
                    onChange={(event) => onChange?.('new_engagement', event.target.value)}
                    error={errors.new_engagement}
                />
            )}
        </div>
    );
}

/**
 * (ai) Upload an old contract (Word or PDF). The file is kept exactly as uploaded; its text becomes a new agreement,
 * opened in the editor to check against the original.
 */
function ImportModal({
    open,
    onClose,
    engagements,
}: {
    open: boolean;
    onClose: () => void;
    engagements: Engagement[];
}) {
    const form = useForm<{ file: File | null; name: string; engagement: string; new_engagement: string }>({
        file: null,
        name: '',
        engagement: '',
        new_engagement: '',
    });
    const close = () => {
        form.reset();
        form.clearErrors();
        onClose();
    };

    return (
        <Modal open={open} onClose={close} title="Import a contract">
            <form
                className="space-y-4"
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/imports', { forceFormData: true, onSuccess: close });
                }}
            >
                <div>
                    <FileDrop
                        accept=".docx,.pdf,application/pdf,application/vnd.openxmlformats-officedocument.wordprocessingml.document"
                        onFile={(file) => form.setData('file', file)}
                    >
                        {form.data.file ? (
                            <>
                                <span className="font-medium text-ink">{form.data.file.name}</span>
                                <span className="text-ink-3">Choose a different file</span>
                            </>
                        ) : (
                            <>
                                <span className="font-medium text-ink">Drop a Word file (.docx) or PDF here</span>
                                <span className="text-ink-3">or click to choose one</span>
                            </>
                        )}
                    </FileDrop>
                    {form.errors.file && <p className="mt-1 text-sm text-danger-ink">{form.errors.file}</p>}
                    <p className="mt-2 text-xs text-ink-3">The file is kept exactly as uploaded.</p>
                </div>
                <TextField
                    label="Name"
                    name="name"
                    value={form.data.name}
                    onChange={(event) => form.setData('name', event.target.value)}
                    hint="Leave blank to use the contract's own title."
                    error={form.errors.name}
                />
                <EngagementPicker
                    engagements={engagements}
                    value={form.data.engagement}
                    onChange={(field, value) => form.setData(field, value)}
                    errors={form.errors}
                />
                <ModalButtons processing={form.processing} onCancel={close} label="Import" />
            </form>
        </Modal>
    );
}
