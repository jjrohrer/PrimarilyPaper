import { Link, usePage } from '@inertiajs/react';

import { Card, LinkButton, Page, Table } from '../../../ui';
import type { SharedProps } from '../../../ui';

interface Agreement {
    id: string;
    title: string;
    version: string;
    content_hash: string;
    published: string | null;
}

export default function AgreementsIndex({ agreements }: { agreements: Agreement[] }) {
    const { current_team } = usePage<SharedProps>().props;

    return (
        <Page
            eyebrow={current_team?.name}
            title="Agreements"
            aside={agreements.length > 0 && <LinkButton href="/templates">New agreement</LinkButton>}
        >
            {agreements.length === 0 ? (
                <Card title="Start your first agreement">
                    <p className="mb-4 max-w-xl text-sm text-stone-600">
                        Pick an open-source standard agreement (a mutual NDA, a cloud service agreement, an AI
                        addendum…) and make it yours: edit it in place, have an AI review it, and publish versions when
                        they&apos;re ready. Or start from a blank page.
                    </p>
                    <LinkButton href="/templates">Browse templates</LinkButton>
                </Card>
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
                                <Link href={`/agreements/${agreement.id}/suggestions`} className="underline">
                                    Suggestions
                                </Link>
                                <Link href={`/agreements/${agreement.id}/reviews`} className="underline">
                                    AI reviews
                                </Link>
                            </td>
                        </tr>
                    ))}
                </Table>
            )}
        </Page>
    );
}
