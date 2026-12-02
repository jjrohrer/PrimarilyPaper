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
                        <del className="bg-red-50 text-red-800 decoration-red-400">{word.text}</del>
                    )}
                    {word.change === 'added' && (
                        <ins className="bg-emerald-50 text-emerald-900 underline decoration-emerald-400">
                            {word.text}
                        </ins>
                    )}
                </span>
            ))}
        </p>
    );
}
