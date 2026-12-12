import { Badge } from '../ui';

/** (ai) One of the counterparty's proposals and what became of it (`counterparty::DecisionDto`). */
export interface Decision {
    section: string;
    text: string;
    reason: string;
    /** (ai) The sender's reason for not accepting it. */
    answer: string | null;
    status: 'open' | 'accepted' | 'rejected' | 'superseded';
    /** (ai) Judged against the newest published version, so it never claims more than the agreement says. */
    outcome:
        | 'accepted'
        | 'accepted_not_published'
        | 'accepted_with_changes'
        | 'adopted'
        | 'not_accepted'
        | 'overtaken'
        | 'open';
    /** (ai) What the published version says, where that isn't what they proposed. */
    published_text: string | null;
}

const badge: Record<Decision['outcome'], { tone: 'neutral' | 'info' | 'concern'; label: string }> = {
    accepted: { tone: 'info', label: 'Accepted' },
    accepted_not_published: { tone: 'info', label: 'Accepted · not yet published' },
    accepted_with_changes: { tone: 'concern', label: 'Accepted with changes' },
    adopted: { tone: 'info', label: 'Adopted' },
    not_accepted: { tone: 'neutral', label: 'Not accepted' },
    overtaken: { tone: 'neutral', label: 'Not accepted · another proposal for this section was chosen' },
    open: { tone: 'concern', label: 'Open' },
};

/** (ai) The counterparty's proposals with what was decided on each; shown to the sender and to the counterparty. */
export function Decisions({ decisions, mine = false }: { decisions: Decision[]; mine?: boolean }) {
    return (
        <ul className="divide-y divide-line-soft rounded-md border border-line-soft text-sm">
            {decisions.map((decision, index) => (
                <li key={index} className="space-y-1 px-3 py-2">
                    <div className="flex flex-wrap items-center gap-2">
                        <Badge tone={badge[decision.outcome].tone}>{badge[decision.outcome].label}</Badge>
                        <span className="font-medium">{decision.section}</span>
                    </div>
                    {decision.text && (
                        <p className="whitespace-pre-wrap">
                            {decision.published_text && <span className="text-ink-3">Proposed: </span>}
                            {decision.text}
                        </p>
                    )}
                    {decision.published_text && (
                        <p className="whitespace-pre-wrap">
                            <span className="text-ink-3">Published text: </span>
                            {decision.published_text}
                        </p>
                    )}
                    {/* (ai) "Your reason" on their own page, so it isn't confused with the answer below it. */}
                    {decision.reason && (
                        <p className="text-ink-2">
                            {mine ? 'Your reason' : 'Their reason'}: {decision.reason}
                        </p>
                    )}
                    {decision.answer && (
                        <p className="border-l-2 border-line pl-3 whitespace-pre-wrap">
                            <span className="text-ink-3">Not accepted because: </span>
                            {decision.answer}
                        </p>
                    )}
                </li>
            ))}
        </ul>
    );
}
