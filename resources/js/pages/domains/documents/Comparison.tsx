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
                <Link href={`/agreements/${id}/edit`} className="text-sm font-medium underline">
                    Back to editing
                </Link>
            }
        >
            <Card title={`Changes from “${comparison.source_title}” version ${comparison.source_version}`}>
                <p className="mb-4 text-sm text-ink-2">
                    This agreement as it stands now (draft {comparison.version}), against the version it was copied
                    from.{' '}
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
