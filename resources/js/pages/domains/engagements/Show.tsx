import { usePage } from '@inertiajs/react';
import { useState } from 'react';

import { Button, Card, LinkButton, MenuItem, MoreMenu, Page, type EngagementRef, type SharedProps } from '../../../ui';
import {
    AgreementList,
    ArchivedAgreements,
    EngagementNameModal,
    ImportModal,
    type Agreement,
    type Signatures,
} from '../documents/AgreementList';

/** (ai) One engagement: its agreements, and new ones started or imported straight into it. */
export default function EngagementShow({
    engagement,
    agreements,
    archived,
    signatures,
    engagements,
    imported,
}: {
    engagement: EngagementRef;
    agreements: Agreement[];
    archived: Agreement[];
    signatures: Signatures;
    engagements: EngagementRef[];
    imported: Record<string, boolean>;
}) {
    const { current_team } = usePage<SharedProps>().props;
    const [importing, setImporting] = useState(false);
    const [naming, setNaming] = useState<EngagementRef | null>(null);
    const start = (
        <>
            <Button variant="secondary" onClick={() => setImporting(true)}>
                Import a contract…
            </Button>
            <LinkButton href="/templates">New agreement</LinkButton>
        </>
    );

    return (
        <Page
            eyebrow={current_team ? `Engagement · ${current_team.name}` : 'Engagement'}
            title={engagement.name}
            aside={
                <div className="flex flex-wrap items-center justify-end gap-2">
                    {agreements.length > 0 && start}
                    <MoreMenu>
                        <MenuItem onClick={() => setNaming(engagement)}>Rename…</MenuItem>
                    </MoreMenu>
                </div>
            }
        >
            {agreements.length > 0 ? (
                <AgreementList
                    agreements={agreements}
                    signatures={signatures}
                    engagements={engagements}
                    imported={imported}
                />
            ) : (
                <Card title="No agreements yet">
                    <p className="mb-4 max-w-xl text-sm text-ink-2">
                        Start one from a template or a blank page, or import an existing contract.
                    </p>
                    <div className="flex flex-wrap gap-2">{start}</div>
                </Card>
            )}
            <ArchivedAgreements archived={archived} />
            <ImportModal
                key={engagement.id}
                open={importing}
                onClose={() => setImporting(false)}
                engagements={engagements}
                into={engagement}
            />
            <EngagementNameModal naming={naming} onClose={() => setNaming(null)} />
        </Page>
    );
}
