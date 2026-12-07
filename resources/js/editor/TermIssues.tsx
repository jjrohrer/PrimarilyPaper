import { Badge, Card, jumpTo } from '../ui';

/** (ai) One defined-term warning from the server (`documents::terms::TermIssueDto`). */
export interface TermIssue {
    kind: 'undefined' | 'lowercase' | 'unused';
    term: string;
    section_id: string;
    reference: string | null;
    message: string;
}

const badge: Record<TermIssue['kind'], { tone: 'info' | 'concern'; label: string }> = {
    undefined: { tone: 'concern', label: 'Not defined' },
    lowercase: { tone: 'concern', label: 'Lowercase' },
    unused: { tone: 'info', label: 'Never used' },
};

/**
 * (ai) The defined-term check under the editor, refreshed with every save: terms defined but never used, written in
 * lowercase, or used but never defined. Warnings only; clicking one goes to the section it is about.
 */
export function TermIssues({ issues, onStandard }: { issues: TermIssue[]; onStandard: boolean }) {
    return (
        <div className="mt-6">
            <Card
                title={
                    <span className="flex flex-wrap items-center gap-2">
                        Defined terms
                        <Badge tone={issues.length === 0 ? 'neutral' : 'concern'}>
                            {issues.length === 0 ? '✓ Nothing to check' : `${issues.length} to check`}
                        </Badge>
                    </span>
                }
            >
                <p className="text-sm text-stone-600">
                    {onStandard
                        ? 'Checks the Cover Page and your Changes against the terms the agreement defines. '
                        : ''}
                    A defined term is a quoted phrase given a meaning (&ldquo;Purpose&rdquo; means &hellip;) or a Cover
                    Page field. These are suggestions, never blockers.
                </p>
                {issues.length > 0 && (
                    <ul className="mt-3 divide-y divide-stone-200 rounded-md border border-stone-200 text-sm">
                        {issues.map((issue) => (
                            <li
                                key={`${issue.kind}-${issue.term}-${issue.section_id}`}
                                className="flex flex-wrap items-baseline gap-2 px-3 py-2"
                            >
                                <Badge tone={badge[issue.kind].tone}>{badge[issue.kind].label}</Badge>
                                <span className="flex-1">{issue.message}</span>
                                <button
                                    type="button"
                                    onClick={() => go(issue.section_id)}
                                    className="cursor-pointer text-stone-600 underline hover:text-stone-900"
                                >
                                    Go to {issue.reference ?? 'it'}
                                </button>
                            </li>
                        ))}
                    </ul>
                )}
            </Card>
        </div>
    );
}

/** (ai) Clauses answer to `jumpTo`; Cover Page fields and Changes have their own ids in their panels. */
function go(id: string) {
    if (document.getElementById(`block-${id}`)) return jumpTo(id);
    const element = document.getElementById(`change-${id}`) ?? document.getElementById(`field-${id}`);
    element?.scrollIntoView({ behavior: 'smooth', block: 'center' });
    element?.focus();
}
