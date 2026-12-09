import type { WordChange } from './types';

/**
 * (ai) A rewording as a person reads it: kept words plain, removed words struck through in red, added words
 * underlined in green. Never shows the new text alone, so nothing changes silently.
 */
export function WordDiff({ words }: { words: WordChange[] }) {
    return (
        <p className="leading-relaxed">
            {words.map((word, index) => (
                <span key={index}>
                    {index > 0 && ' '}
                    {word.change === 'same' && word.text}
                    {word.change === 'removed' && (
                        <del className="bg-danger-soft text-danger-ink decoration-danger-line">{word.text}</del>
                    )}
                    {word.change === 'added' && (
                        <ins className="bg-success-soft text-success-ink underline decoration-success-line">
                            {word.text}
                        </ins>
                    )}
                </span>
            ))}
        </p>
    );
}
