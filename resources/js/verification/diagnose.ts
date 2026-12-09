/**
 * (ai) Where a copy of an agreement differs from what we published, worked out without sending its text: the text is
 * cut into its parts here (by the same rules as the server's `blocks::parts`), and only the title and each part's
 * SHA-256 go to `/verify/diagnose`. A party to the agreement gets the published text back, to see the words.
 */

export interface TextParts {
    title: string;
    cover: string;
    changes: string;
    terms: string;
    credit: string;
}

export type PartName = 'cover' | 'changes' | 'terms' | 'credit';

export const PART_LABELS: Record<PartName, string> = {
    cover: 'the Cover Page',
    changes: 'the Changes',
    terms: 'the Standard Terms',
    credit: 'the credit line',
};

export interface Diagnosis {
    verdict: 'genuine' | 'genuine_other_version' | 'altered' | 'unknown';
    matched_version: string | null;
    signed_version: string | null;
    differs: PartName[];
    terms_known_as: string | null;
    party: boolean;
    compare_text: string | null;
    agreement_url: string | null;
    /** (ai) For an exact copy: who signed it, masked ("s•••@jutly.com"), in signing order. */
    signed_by: { shown: string; key: string; signed_at: string | null }[];
    /** (ai) How many different agreements here share this title. */
    agreements_with_title: number;
    /** (ai) For a party: word for word a DIFFERENT agreement with the same title, not theirs. */
    lookalike: boolean;
    /** (ai) Set here, not by the server: the text had no title line to look it up by. */
    no_title?: boolean;
}

export function textParts(text: string): TextParts {
    const lines = text.replace(/\r\n/g, '\n').split('\n');
    if (lines.length > 0 && lines[lines.length - 1] === '') lines.pop();
    const bodyStart = lines[0]?.startsWith('# ') ? 1 : 0;
    const title = bodyStart === 1 ? lines[0].slice(2) : '';
    const find = (from: number, to: number, test: (line: string) => boolean) => {
        for (let at = from; at < to; at++) if (test(lines[at])) return at;
        return null;
    };
    const termsStart = find(0, lines.length, (line) => line.startsWith('1. '));
    const creditStart =
        termsStart === null ? null : find(termsStart, lines.length, (line) => line.startsWith('Based on the '));
    const changesStart = find(bodyStart, termsStart ?? lines.length, (line) =>
        line.startsWith('Changes. Where they conflict'),
    );
    const join = (from: number, to: number) => lines.slice(Math.min(from, to), to).join('\n').trim();
    return {
        title,
        cover: join(bodyStart, changesStart ?? termsStart ?? lines.length),
        changes: changesStart === null ? '' : join(changesStart, termsStart ?? lines.length),
        terms: termsStart === null ? '' : join(termsStart, creditStart ?? lines.length),
        credit: creditStart === null ? '' : join(creditStart, lines.length),
    };
}

export async function sha256Hex(text: string): Promise<string> {
    const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(text));
    return Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, '0')).join('');
}

const partHash = async (part: string) => (part.trimEnd() === '' ? '' : sha256Hex(`${part.trimEnd()}\n`));

const collapse = (text: string) => text.split(/\s+/).filter(Boolean).join(' ');

export async function diagnose(text: string): Promise<Diagnosis | null> {
    const parts = textParts(text);
    // (ai) Text copied out of a PDF viewer is one long line: no title line to cut off. Send its opening instead.
    const flattened = text.trim().split('\n').length < 3;
    const untitled: Diagnosis = {
        verdict: 'unknown',
        matched_version: null,
        signed_version: null,
        differs: [],
        terms_known_as: null,
        party: false,
        compare_text: null,
        agreement_url: null,
        signed_by: [],
        agreements_with_title: 0,
        lookalike: false,
        no_title: true,
    };
    if (!parts.title && !flattened) return untitled;
    const query = new URLSearchParams({
        title: flattened ? '' : parts.title,
        head: flattened ? collapse(text).slice(0, 200) : '',
        words: await sha256Hex(collapse(text)),
        full: await sha256Hex(text),
        cover: await partHash(parts.cover),
        changes: await partHash(parts.changes),
        terms: await partHash(parts.terms),
        credit: await partHash(parts.credit),
    });
    try {
        const response = await fetch(`/verify/diagnose?${query}`, { headers: { Accept: 'application/json' } });
        if (!response.ok) return null;
        const found = (await response.json()) as Diagnosis;
        return flattened && found.verdict === 'unknown' ? untitled : found;
    } catch {
        return null;
    }
}

/** (ai) One stretch where two texts' words part ways: a little shared context, then what each says. */
export interface WordDifference {
    before: string;
    published: string;
    copy: string;
    after: string;
}

/**
 * (ai) The stretch between the first and last differing word (shared words trimmed from both ends), with a few words
 * of context. Long stretches are cut short: it's to point at the change, not to reprint the agreement.
 */
export function wordDifference(published: string, copy: string): WordDifference | null {
    const a = published.split(/\s+/).filter(Boolean);
    const b = copy.split(/\s+/).filter(Boolean);
    let start = 0;
    while (start < a.length && start < b.length && a[start] === b[start]) start++;
    if (start === a.length && start === b.length) return null;
    let end = 0;
    while (end < a.length - start && end < b.length - start && a[a.length - 1 - end] === b[b.length - 1 - end]) end++;
    const cut = (words: string[]) => (words.length > 60 ? `${words.slice(0, 60).join(' ')} …` : words.join(' '));
    return {
        before: a.slice(Math.max(0, start - 8), start).join(' '),
        published: cut(a.slice(start, a.length - end)),
        copy: cut(b.slice(start, b.length - end)),
        after: a.slice(a.length - end, a.length - end + 8).join(' '),
    };
}
