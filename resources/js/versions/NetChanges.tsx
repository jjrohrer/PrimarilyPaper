import { Badge, WordDiff } from '../ui';
import type { WordChange } from '../ui';

/** (ai) The publisher's note on a version: what changed and why. */
export interface VersionNote {
    version: string;
    note: string;
}

/** (ai) The publisher's notes on the versions in a span, shown above its redline: the why beside the what. */
export function VersionNotes({ notes }: { notes: VersionNote[] }) {
    if (notes.length === 0) return null;
    return (
        <ul className="mb-3 space-y-2 text-sm">
            {notes.map((each) => (
                <li key={each.version} className="border-l-2 border-line pl-3">
                    <span className="font-medium">Note on version {each.version}:</span>{' '}
                    <span className="whitespace-pre-wrap">{each.note}</span>
                </li>
            ))}
        </ul>
    );
}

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
    if (changes.length === 0) return <p className="text-sm text-ink-3">No changes.</p>;

    return (
        <ul className="divide-y divide-line-soft rounded-md border border-line-soft text-sm">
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
