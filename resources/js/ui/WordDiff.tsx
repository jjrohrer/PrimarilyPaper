import type { WordChange } from './types';

/**
 * (ai) A rewording as a person reads it: kept words plain, removed words struck through in red, added words
 * underlined in green. Never shows the new text alone, so nothing changes silently. The underline is the darker
 * success ink so added words stand out without colour (A11Y-14), and each run says "added" or "removed" to screen
 * readers, which don't announce <ins> and <del> by default.
 */
export function WordDiff({ words }: { words: WordChange[] }) {
    // (ai) Punctuation hugs the word before it ("advertisements," not "advertisements ,"): runs say whether a space
    // comes first.
    const runs: { change: WordChange['change']; text: string; spaced: boolean }[] = [];
    for (const word of words) {
        const spaced = word.space_before !== false;
        const last = runs[runs.length - 1];
        if (last && last.change === word.change) last.text += `${spaced ? ' ' : ''}${word.text}`;
        else runs.push({ change: word.change, text: word.text, spaced });
    }

    // (ai) "↵" marks the end of a table's row (`changes::text`): shown as a line break.
    const lined = (text: string) => text.replace(/ ?↵ ?/g, '\n');

    return (
        <p className="leading-relaxed whitespace-pre-line">
            {runs.map((run, index) => (
                <span key={index}>
                    {index > 0 && run.spaced && ' '}
                    {run.change === 'same' && lined(run.text)}
                    {run.change === 'removed' && (
                        <del className="bg-danger-soft text-danger-ink decoration-danger-ink">
                            <span className="sr-only">[removed: </span>
                            {lined(run.text)}
                            <span className="sr-only">]</span>
                        </del>
                    )}
                    {run.change === 'added' && (
                        <ins className="bg-success-soft text-success-ink underline decoration-success-ink decoration-2 underline-offset-2">
                            <span className="sr-only">[added: </span>
                            {lined(run.text)}
                            <span className="sr-only">]</span>
                        </ins>
                    )}
                </span>
            ))}
        </p>
    );
}
