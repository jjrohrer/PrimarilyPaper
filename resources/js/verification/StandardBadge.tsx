import { ExternalLink } from '../ui';

export interface StandardCheck {
    name: string;
    expected: string;
    actual: string | null;
    matches: boolean;
    source_url: string;
    source_file: string;
    source_commit: string;
}

/**
 * (ai) Whether an agreement's Standard Terms are word for word the published standard it names, checkable without
 * trusting us: the fingerprint of the Standard Terms block, and the publisher's file at the commit it came from. Shown
 * where people read the agreement, so "you only need to read the Cover Page and the Changes" holds as they sign.
 */
export function StandardBadge({ check }: { check: StandardCheck }) {
    // (ai) "pending": converted from the publisher's Google Doc, not yet pinned to a commit on GitHub.
    const pending = check.source_commit === 'pending';
    const upstream = pending
        ? check.source_url
        : `${check.source_url}/blob/${check.source_commit}/${check.source_file}`;

    if (!check.matches) {
        return (
            <p className="rounded-md bg-danger-soft px-4 py-3 text-sm text-danger-ink ring-1 ring-danger-line">
                ✗ The Standard Terms differ from the published {check.name}. Review them closely: this agreement changes
                more than its Cover Page and Changes show.
            </p>
        );
    }

    return (
        <div className="rounded-md bg-success-soft px-4 py-3 text-sm text-success-ink ring-1 ring-success-line">
            <p>
                ✓ The Standard Terms match the published <ExternalLink href={upstream}>{check.name}</ExternalLink>{' '}
                exactly. All deal-specific terms are on the Cover Page and in Changes.
            </p>
            <details className="mt-1 text-xs text-success-ink">
                <summary>Details</summary>
                <p className="mt-1 font-mono break-all">
                    Standard Terms sha256 {check.expected} · {check.source_file}{' '}
                    {pending ? '(GitHub copy pending)' : `@ ${check.source_commit.slice(0, 12)}`}
                </p>
            </details>
        </div>
    );
}
