import { Badge } from '../ui';

/** (ai) One of the other side's proposals and what became of it (`counterparty::DecisionDto`). */
export interface Decision {
    section: string;
    text: string;
    reason: string;
    status: 'open' | 'accepted' | 'rejected' | 'superseded';
}

const badge: Record<Decision['status'], { tone: 'neutral' | 'info' | 'concern'; label: string }> = {
    accepted: { tone: 'info', label: '✓ Accepted' },
    rejected: { tone: 'neutral', label: 'Not accepted' },
    superseded: { tone: 'neutral', label: 'Not accepted' },
    open: { tone: 'concern', label: 'Still open' },
};

/** (ai) The other side's proposals with what was decided on each; shown to the sender and to the other side. */
export function Decisions({ decisions }: { decisions: Decision[] }) {
    return (
        <ul className="divide-y divide-stone-200 rounded-md border border-stone-200 text-sm">
            {decisions.map((decision, index) => (
                <li key={index} className="space-y-1 px-3 py-2">
                    <div className="flex flex-wrap items-center gap-2">
                        <Badge tone={badge[decision.status].tone}>{badge[decision.status].label}</Badge>
                        <span className="font-medium">{decision.section}</span>
                    </div>
                    {decision.text && <p className="whitespace-pre-wrap">{decision.text}</p>}
                    {decision.reason && <p className="text-stone-600">Why: {decision.reason}</p>}
                </li>
            ))}
        </ul>
    );
}
