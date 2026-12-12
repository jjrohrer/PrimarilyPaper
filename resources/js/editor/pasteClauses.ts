/**
 * (ai) A paste of several paragraphs becomes several clauses (editor review ED-9, ED-10): plain text split on its
 * paragraphs, or Word's HTML with each list paragraph's level kept as nesting. Word's own numbers and tabs go (the
 * agreement numbers itself), and a short leading caption ("Confidentiality.") becomes the clause's heading. Formatting
 * is dropped, as for any paste.
 */
export interface PastedClause {
    /** (ai) 1 for a top-level clause, 2 for a sub-clause of the one before, and so on. */
    level: number;
    heading: string | null;
    text: string;
}

const NUMBER = /^\s*(?:\(?[0-9]{1,3}(?:\.[0-9]{1,3})*\.?\)?|\(?[a-zA-Z]\)|\(?[ivxlc]{1,5}\)|[a-zA-Z]\.)[\s\t ]+/;
const CAPTION =
    /^([A-Z][A-Za-z'’&-]*(?:\s+(?:[A-Z][A-Za-z'’&-]*|of|and|or|the|to|for|in|on|by|with)){0,6})\.\s+(\S[\s\S]*)$/;

function tidy(text: string) {
    return text
        .replace(/[\t ]+/g, ' ')
        .replace(/\s+/g, ' ')
        .trim();
}

function clause(raw: string, level: number): PastedClause | null {
    let text = tidy(raw);
    const number = NUMBER.exec(text);
    if (number) {
        // (ai) "10.1" says it's one level down from "10." when Word didn't say so itself.
        const dotted = number[0].trim().replace(/\.$/, '').split('.').length;
        if (level === 1 && dotted > 1) level = dotted;
        text = text.slice(number[0].length);
    }
    if (!text) return null;
    const caption = CAPTION.exec(text);
    return caption ? { level, heading: caption[1], text: caption[2].trim() } : { level, heading: null, text };
}

function fromWord(html: string): PastedClause[] {
    const page = new DOMParser().parseFromString(html, 'text/html');
    // (ai) Word writes each list number in a span marked mso-list:Ignore; it isn't part of the text.
    page.querySelectorAll('[style*="mso-list:Ignore"], [style*="mso-list: Ignore"]').forEach((node) => node.remove());
    const out: PastedClause[] = [];
    page.body.querySelectorAll('p, li, h1, h2, h3, h4, h5, h6').forEach((node) => {
        if (node.querySelector('p, li')) return;
        const style = node.getAttribute('style') ?? '';
        const level = Number(/level(\d+)/.exec(style)?.[1] ?? '1');
        const pasted = clause(node.textContent ?? '', level);
        if (pasted) out.push(pasted);
    });
    return out;
}

function fromPlain(text: string): PastedClause[] {
    const normalized = text.replace(/\r\n?/g, '\n').trim();
    // (ai) Blank lines separate paragraphs when there are any (lines inside one are wrapped text); else each line is one.
    const parts = /\n\s*\n/.test(normalized) ? normalized.split(/\n\s*\n/) : normalized.split('\n');
    return parts.map((part) => clause(part, 1)).filter((each): each is PastedClause => each !== null);
}

/** (ai) The clauses in a paste, or null when it's a single paragraph (which is simply typed in where the caret is). */
export function pastedClauses(data: DataTransfer): PastedClause[] | null {
    const html = data.getData('text/html');
    const plain = data.getData('text/plain');
    const clauses = html && /<(p|li)[\s>]/i.test(html) ? fromWord(html) : fromPlain(plain);
    if (clauses.length < 2) return null;
    // (ai) Levels count from the shallowest pasted paragraph, which sits where the caret was.
    const top = Math.min(...clauses.map((each) => each.level));
    return clauses.map((each) => ({ ...each, level: each.level - top + 1 }));
}
