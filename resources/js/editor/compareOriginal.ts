import { tableRows, titled, type Section } from '../ui';

export interface OriginalLine {
    text: string;
    /** (ai) A running header, footer or page number, which a conversion leaves out. */
    margin: boolean;
}

export interface OriginalComparison {
    /** (ai) Lines, by index, whose text isn't in the agreement. */
    missing: Set<number>;
    /** (ai) Lines whose text is there under another number: the agreement's number, or null when it has none there. */
    renumbered: Map<number, string | null>;
    /** (ai) Sections with text the original doesn't have. */
    extra: Section[];
    /** (ai) How many clauses had their number compared, and how many couldn't: the file's text holds no number. */
    numbersCompared: number;
    numbersUnread: number;
}

/** (ai) Text already matched to a line of the original. */
const USED = '\n';
/** (ai) The full stop the agreement adds after a heading or drops from the title; the original may not have it. */
const STOP = '\u0002';

/** (ai) Spacing and the style of quotation marks and dashes vary from file to file; every other character counts. */
const plain = (text: string) =>
    text
        .replace(/[‘’‚‛′`]/g, "'")
        .replace(/[“”„‟″«»]/g, '"')
        .replace(/[‐‑‒–—―−]/g, '-')
        .normalize('NFKC')
        .replace(/[\s\p{Cf}]/gu, '');

/** (ai) A clause's own number: "3.", "3.2", "Section 3", "(a)", "a.", "(iv)", "II.". Not the "30" of "30 days". */
const NUMBER =
    /^((?:section|article|clause)\s+(?:\d{1,3}(?:\.\d{1,3})*|[ivxlc]{1,6})[.):]?|\d{1,3}(?:\.\d{1,3})+[.)]?|\d{1,3}[.)]|\([a-z]{1,5}\)|(?:[a-z]|[ivxlc]{1,6})[.)])\s+(?=\S)/i;

const bareNumber = (number: string) =>
    number.replace(/^(?:section|article|clause)\s+/i, '').replace(/^\(|[.):]+$/g, '');

const placeOf = (section: Section) => section.reference?.replace(/^Section /, '') ?? null;

function textOf(section: Section) {
    if (section.kind === 'table') return plain(tableRows(section.text).flat().join(' '));
    if (section.kind === 'title') return plain(section.text) + STOP;
    if (!section.heading) return plain(section.text);
    const heading = titled(section.heading);
    const added = heading !== section.heading.trimEnd();
    return plain(added ? section.heading : heading) + (added ? STOP : '') + plain(section.text);
}

/**
 * (ai) Finds each line of the original in the agreement, longest first, using up the text it matches: a word said
 * twice in the original has to be there twice, and what's left over at the end isn't in the original. A line that
 * starts with a clause number is matched to the section that starts with its text, and the two numbers are compared.
 */
export function compareOriginal(lines: OriginalLine[], sections: Section[]): OriginalComparison {
    const left = sections.map(textOf);
    const missing = new Set<number>();
    /** (ai) Numbered lines: the section each starts, or -1 when its text is there but doesn't start a section. */
    const starts = new Map<number, number>();

    /** (ai) Where the text sits in a section, and how much of the section it covers. */
    const within = (text: string, wanted: string): [number, number] | null => {
        const at = text.replace(STOP, '.').indexOf(wanted);
        if (at >= 0) return [at, wanted.length];
        // (ai) "Fees" or "Fees:" on a line of its own is the heading "Fees."
        const heading = wanted.replace(/[.:]+$/, '');
        const end = text.indexOf(STOP);
        return heading !== wanted && end >= 0 && text.slice(0, end).endsWith(heading)
            ? [end - heading.length, heading.length]
            : null;
    };
    /** (ai) Uses up the text and returns its section: one it starts if there is one, the same number first. */
    const take = (wanted: string, number?: string) => {
        const found = left.flatMap((text, section) => {
            const place = within(text, wanted);
            return place ? [{ section, at: place[0], length: place[1] }] : [];
        });
        const best =
            found.find(
                ({ section, at }) =>
                    at === 0 && number !== undefined && bareNumber(sections[section].label ?? '') === number,
            ) ??
            found.find(({ at }) => at === 0) ??
            found[0];
        if (!best) return null;
        const text = left[best.section];
        left[best.section] = text.slice(0, best.at) + USED + text.slice(best.at + best.length);
        return best;
    };

    lines
        .map((line, index) => ({ index, margin: line.margin, text: line.text, whole: plain(line.text) }))
        .filter((line) => !line.margin && line.whole !== '')
        .sort((a, b) => b.whole.length - a.whole.length)
        .forEach(({ index, text, whole }) => {
            if (take(whole)) return;
            const number = NUMBER.exec(text);
            const found = number && take(plain(text.slice(number[0].length)), bareNumber(number[1]));
            if (!found) missing.add(index);
            else starts.set(index, found.at === 0 && sections[found.section].label ? found.section : -1);
        });

    const extra = sections.filter((_, index) => left[index].replaceAll(USED, '').replace(STOP, '') !== '');
    const renumbered = new Map<number, string | null>();
    // (ai) The agreement's place for the last "2.1" above a line: its "(a)" has to be inside the same clause.
    let parent: string | null = null;
    lines.forEach((line, index) => {
        const number = NUMBER.exec(line.text)?.[1];
        const section = starts.get(index);
        if (number === undefined || (section === undefined && !missing.has(index))) return;
        const own = bareNumber(number);
        const place = section === undefined || section < 0 ? null : placeOf(sections[section]);
        const decimal = /^\d/.test(own);
        if (section !== undefined) {
            const same = place !== null && bareNumber(sections[section].label ?? '') === own;
            const inside = decimal || parent === null || place?.startsWith(`${parent}(`);
            if (!same || !inside) renumbered.set(index, place);
        }
        if (decimal) parent = place;
    });

    const compared = new Set([...starts.values()].filter((section) => section >= 0));
    const unread = sections.filter(
        (section, index) => section.label && !compared.has(index) && !extra.includes(section),
    );

    return { missing, renumbered, extra, numbersCompared: compared.size, numbersUnread: unread.length };
}
