import { Form, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { Button, Card, LinkButton, Modal, ModalButtons, Page, Table, TextField } from '../../../ui';
import type { SharedProps } from '../../../ui';
import { ExplainerCarousel } from '../../../explainers/ExplainerCarousel';

interface Agreement {
    id: string;
    title: string;
    version: string;
    content_hash: string;
    published: string | null;
}

export default function AgreementsIndex({ agreements, archived }: { agreements: Agreement[]; archived: Agreement[] }) {
    const { current_team } = usePage<SharedProps>().props;
    const [renaming, setRenaming] = useState<Agreement | null>(null);
    const [archiving, setArchiving] = useState<Agreement | null>(null);
    const [showArchived, setShowArchived] = useState(false);

    return (
        <Page
            eyebrow={current_team?.name}
            title="Agreements"
            aside={agreements.length > 0 && <LinkButton href="/templates">New agreement</LinkButton>}
        >
            {agreements.length === 0 ? (
                <>
                    <ExplainerCarousel />
                    <Card title="Start your first agreement">
                        <p className="mb-4 max-w-xl text-sm text-stone-600">
                            Pick an open-source standard agreement (a mutual NDA, a cloud service agreement, an AI
                            addendum…) and make it yours: edit it in place, have an AI review it, and publish versions
                            when they&apos;re ready. Or start from a blank page.
                        </p>
                        <LinkButton href="/templates">Browse templates</LinkButton>
                    </Card>
                </>
            ) : (
                <Table head={['Title', 'Published', 'Draft', 'Hash', '']}>
                    {agreements.map((agreement) => (
                        <tr key={agreement.id}>
                            <td className="px-3 py-2 font-medium">{agreement.title}</td>
                            <td className="px-3 py-2 tabular-nums">{agreement.published ?? '—'}</td>
                            <td className="px-3 py-2 text-stone-500 tabular-nums">{agreement.version}</td>
                            <td className="px-3 py-2 font-mono text-xs text-stone-500">
                                {agreement.content_hash.slice(0, 16)}…
                            </td>
                            <td className="space-x-4 px-3 py-2 text-right whitespace-nowrap">
                                <Link href={`/agreements/${agreement.id}/edit`} className="font-medium underline">
                                    Edit
                                </Link>
                                <Link href={`/agreements/${agreement.id}/versions`} className="underline">
                                    Versions
                                </Link>
                                <Link href={`/agreements/${agreement.id}/signatures`} className="underline">
                                    Signatures
                                </Link>
                                <Link href={`/agreements/${agreement.id}/suggestions`} className="underline">
                                    Suggestions
                                </Link>
                                <Link href={`/agreements/${agreement.id}/reviews`} className="underline">
                                    AI reviews
                                </Link>
                                <button
                                    type="button"
                                    onClick={() => setRenaming(agreement)}
                                    className="text-stone-500 underline hover:text-stone-900"
                                >
                                    Rename
                                </button>
                                <button
                                    type="button"
                                    onClick={() => setArchiving(agreement)}
                                    className="text-stone-500 underline hover:text-stone-900"
                                >
                                    Archive
                                </button>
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
                            <Table head={['Title', 'Published', 'Draft', '']}>
                                {archived.map((agreement) => (
                                    <tr key={agreement.id} className="text-stone-500">
                                        <td className="px-3 py-2">{agreement.title}</td>
                                        <td className="px-3 py-2 tabular-nums">{agreement.published ?? '—'}</td>
                                        <td className="px-3 py-2 tabular-nums">{agreement.version}</td>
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
