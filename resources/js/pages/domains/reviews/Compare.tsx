import { AskAi, Badge, Card, ClauseText, FoldedFingerprint, Page } from '../../../ui';
import type { Fingerprint, Section, Severity } from '../../../ui';

interface Finding {
    section_id: string;
    severity: Severity;
    comment: string;
}

interface Review {
    id: string;
    reviewer: string;
    client: string;
    reviewed_hash: string;
    summary: string;
    findings: Finding[];
    created_at: string;
}

interface Props {
    agreement: {
        id: string;
        title: string;
        version: string;
        content_hash: string;
        sections: Section[];
    };
    reviews: Review[];
    fingerprint: Fingerprint;
}

const severityOrder: Severity[] = ['blocker', 'concern', 'info'];

export default function Compare({ agreement, reviews, fingerprint }: Props) {
    const flaggedBy = (sectionId: string) =>
        reviews.flatMap((review) =>
            review.findings
                .filter((finding) => finding.section_id === sectionId)
                .map((finding) => ({ ...finding, reviewer: review.reviewer })),
        );

    return (
        <Page
            eyebrow={`Reviews of version ${agreement.version.replace(/^(\d+\.\d+)\.0$/, '$1')}`}
            title={agreement.title}
            aside={<FoldedFingerprint fingerprint={fingerprint} />}
        >
            <div className="mb-6">
                <AskAi title={agreement.title} task="review" />
            </div>
            <div className="mb-8 grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                {reviews.length === 0 && (
                    <Card title="No reviews yet" muted>
                        <p className="text-sm text-stone-600">Reviews from connected AI tools appear here.</p>
                    </Card>
                )}
                {reviews.map((review) => (
                    <Card key={review.id} title={review.reviewer}>
                        <p className="text-sm">{review.summary}</p>
                        <p className="mt-2 text-xs text-stone-500">
                            {review.findings.length} findings · via {review.client}
                        </p>
                    </Card>
                ))}
            </div>

            <div className="space-y-2">
                {agreement.sections.map((section) => {
                    const findings = flaggedBy(section.id).sort(
                        (a, b) => severityOrder.indexOf(a.severity) - severityOrder.indexOf(b.severity),
                    );
                    const reviewersFlagging = new Set(findings.map((finding) => finding.reviewer)).size;

                    return (
                        <div
                            key={section.id}
                            className="grid gap-3 border-b border-stone-200 py-3 md:grid-cols-[minmax(0,3fr)_minmax(0,2fr)]"
                            style={{ paddingLeft: `${(section.depth - 1) * 1.5}rem` }}
                        >
                            <ClauseText section={section} />
                            <div className="space-y-2">
                                {reviewersFlagging > 1 && (
                                    <Badge>
                                        {reviewersFlagging} of {reviews.length} reviewers commented
                                    </Badge>
                                )}
                                {findings.map((finding, index) => (
                                    <div key={index} className="text-sm">
                                        <Badge tone={finding.severity}>{finding.severity}</Badge>{' '}
                                        <span className="font-medium">{finding.reviewer}:</span> {finding.comment}
                                    </div>
                                ))}
                            </div>
                        </div>
                    );
                })}
            </div>
        </Page>
    );
}
