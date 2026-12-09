import { Badge, WordDiff } from '../ui';
import type { WordChange } from '../ui';

export interface NetChange {
    kind: 'added' | 'removed' | 'reworded' | 'moved';
    section_id: string;
    before: string | null;
    after: string | null;
    words: WordChange[];
}

const label = {
    added: 'Added',
    removed: 'Removed',
    reworded: 'Reworded',
    moved: 'Moved',
};

/**
 * (ai) What changed between two versions, section by section: rewording as a word diff, and an added or removed
 * section's whole text (a usability test found added sections cut to their first words).
 */
export function NetChanges({ changes }: { changes: NetChange[] }) {
    if (changes.length === 0) return <p className="text-sm text-stone-500">No changes.</p>;

    return (
        <ul className="divide-y divide-stone-200 rounded-md border border-stone-200 text-sm">
            {changes.map((change, index) => (
                <li key={`${change.section_id}-${change.kind}-${index}`} className="space-y-1 px-3 py-2">
                    <div className="flex flex-wrap items-center gap-2">
                        <Badge>{label[change.kind]}</Badge>
                        <span className="font-medium">
                            {change.kind === 'moved'
                                ? `${change.before} → ${change.after}`
                                : (change.after ?? change.before)}
                        </span>
                    </div>
                    {change.kind !== 'moved' && change.words.length > 0 && <WordDiff words={change.words} />}
                </li>
            ))}
        </ul>
    );
}
