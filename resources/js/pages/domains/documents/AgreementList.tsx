import { Form, Link, router, useForm } from '@inertiajs/react';
import { useState } from 'react';

import {
    Badge,
    Button,
    FileDrop,
    MenuItem,
    Modal,
    ModalButtons,
    MoreMenu,
    Select,
    Table,
    TextButton,
    TextField,
    type EngagementRef,
} from '../../../ui';
import { CopyModal } from '../../../editor/CopyModal';

export interface Agreement {
    id: string;
    title: string;
    version: string;
    content_hash: string;
    published: string | null;
    engagement_id: string | null;
    /** (ai) For a copy: the agreement and version it started from. */
    copied_from: string | null;
}

type SigningState = 'open' | 'completed' | 'declined';

/** (ai) Each agreement's newest signature request, by agreement id (withdrawn ones left out). */
export type Signatures = Record<string, { state: SigningState; version: string; title: string }>;

const signingBadge: Record<SigningState, { tone: 'neutral' | 'info' | 'success' | 'blocker'; label: string }> = {
    open: { tone: 'info', label: 'Out for signature' },
    completed: { tone: 'success', label: '✓ Signed' },
    declined: { tone: 'blocker', label: 'Declined' },
};

/** (ai) A table of agreements with everything that can be done to one from a list. */
export function AgreementList({
    agreements,
    signatures,
    engagements,
    imported,
}: {
    agreements: Agreement[];
    signatures: Signatures;
    engagements: EngagementRef[];
    /** (ai) Imported agreements, by id: whether the conversion has been checked against the original. */
    imported: Record<string, boolean>;
}) {
    const [renaming, setRenaming] = useState<Agreement | null>(null);
    const [archiving, setArchiving] = useState<Agreement | null>(null);
    const [moving, setMoving] = useState<Agreement | null>(null);
    const [copying, setCopying] = useState<Agreement | null>(null);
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
                <MenuItem onClick={() => setRenaming(agreement)}>Rename…</MenuItem>
                <MenuItem onClick={() => setMoving(agreement)}>Move to engagement…</MenuItem>
                <MenuItem onClick={() => setCopying(agreement)}>Start a new agreement from this…</MenuItem>
                <MenuItem onClick={() => setArchiving(agreement)}>Archive…</MenuItem>
            </MoreMenu>
        </>
    );

    return (
        <>
            <Table head={['Title', 'Published', '']}>
                {agreements.map((agreement) => (
                    <tr key={agreement.id}>
                        <td className="px-3 py-2 font-medium">
                            <Link href={`/agreements/${agreement.id}/edit`} className="hover:underline">
                                {agreement.title}
                            </Link>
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
                            {agreement.published === null && (
                                <span className="block text-xs text-ink-3">draft only</span>
                            )}
                        </td>
                        <td className="hidden space-x-4 px-3 py-2 text-right whitespace-nowrap sm:table-cell">
                            {actions(agreement)}
                        </td>
                    </tr>
                ))}
            </Table>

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
        </>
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

/** (ai) The archived agreements, folded away under their count. */
export function ArchivedAgreements({ archived }: { archived: Agreement[] }) {
    const [showArchived, setShowArchived] = useState(false);
    if (archived.length === 0) return null;

    return (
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
                                    {agreement.published === null && <span className="block text-xs">draft only</span>}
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
    );
}

/** (ai) Names an engagement: a new one (no id) or renaming one. */
export function EngagementNameModal({
    naming,
    onClose,
}: {
    naming: { id?: string; name: string } | null;
    onClose: () => void;
}) {
    return (
        <Modal
            open={naming !== null}
            onClose={() => onClose()}
            title={naming?.id ? 'Rename engagement' : 'New engagement'}
        >
            {naming && (
                <Form
                    action={naming.id ? `/engagements/${naming.id}` : '/engagements'}
                    method={naming.id ? 'put' : 'post'}
                    onSuccess={() => onClose()}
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
                                onCancel={() => onClose()}
                                label={naming.id ? 'Rename' : 'Create'}
                            />
                        </>
                    )}
                </Form>
            )}
        </Modal>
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
    engagements: EngagementRef[];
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
export function ImportModal({
    open,
    onClose,
    engagements,
    into = null,
}: {
    open: boolean;
    onClose: () => void;
    engagements: EngagementRef[];
    /** (ai) The engagement being worked in: the contract goes there, without asking. */
    into?: EngagementRef | null;
}) {
    const form = useForm<{ file: File | null; name: string; engagement: string; new_engagement: string }>({
        file: null,
        name: '',
        engagement: into?.id ?? '',
        new_engagement: '',
    });
    const close = () => {
        form.reset();
        form.clearErrors();
        onClose();
    };

    return (
        <Modal open={open} onClose={close} title={into ? `Import a contract into ${into.name}` : 'Import a contract'}>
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
                {into ? (
                    form.errors.engagement && <p className="text-sm text-danger-ink">{form.errors.engagement}</p>
                ) : (
                    <EngagementPicker
                        engagements={engagements}
                        value={form.data.engagement}
                        onChange={(field, value) => form.setData(field, value)}
                        errors={form.errors}
                    />
                )}
                <ModalButtons processing={form.processing} onCancel={close} label="Import" />
            </form>
        </Modal>
    );
}
