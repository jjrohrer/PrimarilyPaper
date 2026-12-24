import { Link } from '@inertiajs/react';

import { Card, Page } from '../../../ui';
import { NetChanges, type NetChange } from '../../../versions/NetChanges';

interface Props {
    id: string;
    title: string;
    comparison: {
        source_id: string;
        source_title: string;
        source_version: string;
        version: string;
        changes: NetChange[];
    };
}

/** (ai) An agreement against the previous agreement it was copied from: every section that differs. */
export default function Comparison({ id, title, comparison }: Props) {
    return (
        <Page
            eyebrow="Compared with the previous agreement"
            title={title}
            aside={
                <div className="flex flex-wrap items-center gap-4 text-sm font-medium">
                    <Link href={`/agreements/${id}/edit`} className="underline">
                        Back to editing
                    </Link>
                    {/* (ai) A plain link: the file downloads rather than opening as a page. */}
                    <a
                        href={`/agreements/${id}/comparison/pdf`}
                        title="The whole agreement with every change marked, to print or send"
                        className="rounded-md bg-action px-3 py-1.5 text-on-action hover:bg-action-hover"
                    >
                        Download redline (PDF)
                    </a>
                </div>
            }
        >
            <Card title={`Changes from “${comparison.source_title}” version ${comparison.source_version}`}>
                <p className="mb-4 text-sm text-ink-2">
                    This agreement as it stands now, unpublished edits included, against the version it was copied from.{' '}
                    <Link href={`/agreements/${comparison.source_id}/versions`} className="underline">
                        Open the previous agreement
                    </Link>
                </p>
                {comparison.changes.length > 0 ? (
                    <NetChanges changes={comparison.changes} />
                ) : (
                    <p className="text-sm text-ink-3">No changes yet. The text matches the previous agreement.</p>
                )}
            </Card>
        </Page>
    );
}
