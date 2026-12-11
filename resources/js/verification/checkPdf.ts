/**
 * (ai) What `check_pdf.py` does, in this browser: find the text attached to one of our PDFs, hash it, and read the
 * fingerprint the PDF states about itself (`sha256:…` in its metadata). The PDF is read here and never uploaded.
 */

export interface PdfAttachment {
    name: string;
    bytes: number;
    hash: string;
    /** (ai) The text fingerprints this file mentions (a signature record names the text it signs). */
    names: string[];
    /** (ai) For a signature record: the last seal, redone from the signers it lists (see `seal`). */
    signed: string | null;
}

/** (ai) Where the words printed on the pages differ from the attached text, spaces removed. */
export interface PrintedDifference {
    signed: string;
    printed: string;
}

export interface PdfCheck {
    attachments: PdfAttachment[];
    /** (ai) Text fingerprints the PDF states about itself (`sha256:…`, normally exactly one). */
    stated: string[];
    /** (ai) Signature record fingerprints it states (`record-sha256:…`, on a signed copy). */
    records: string[];
    /** (ai) Signed fingerprints it states (`signed-sha256:…`). */
    signed: string[];
    /**
     * (ai) For the attached agreement text: where the printed pages say something else (a forger can change the pages
     * and keep the attachment). Empty when they agree; null when the pages couldn't be read.
     */
    printed: PrintedDifference | null | 'same';
    /** (ai) The PDF predates printing the sentence that introduces the Changes (a known gap, not tampering). */
    older: boolean;
    /** (ai) SHA-256 of the attached text's Standard Terms block (`standardTerms`), when it has one. */
    standard: string | null;
    /** (ai) The attached agreement text itself (the attachment that starts with its "# " title line), if any. */
    text: string | null;
    /** (ai) The signers the signature record inside lists (full email, ISO time), in signing order. */
    signers: { email: string; at: string }[];
}

/**
 * (ai) The Standard Terms block of a signed text, by the same rule as the server and check_pdf.py: from the first
 * top-level clause line ("1. …") up to, not including, the credit line ("Based on the …"), with one final newline.
 */
export function standardTerms(text: string): string | null {
    const lines = text.split('\n');
    const start = lines.findIndex((line) => line.startsWith('1. '));
    if (start < 0) return null;
    const end = lines.findIndex((line, index) => index > start && line.startsWith('Based on the '));
    if (end < 0) return null;
    return `${lines.slice(start, end).join('\n').trimEnd()}\n`;
}

/** (ai) Bytes as a string with one character per byte, so regular expressions can find PDF syntax. */
function binary(bytes: Uint8Array): string {
    let out = '';
    for (let at = 0; at < bytes.length; at += 0x8000) {
        out += String.fromCharCode(...bytes.subarray(at, at + 0x8000));
    }
    return out;
}

async function inflate(bytes: Uint8Array): Promise<Uint8Array | null> {
    try {
        const stream = new Blob([new Uint8Array(bytes)]).stream().pipeThrough(new DecompressionStream('deflate'));
        return new Uint8Array(await new Response(stream).arrayBuffer());
    } catch {
        return null;
    }
}

async function sha256(bytes: Uint8Array): Promise<string> {
    const digest = await crypto.subtle.digest('SHA-256', new Uint8Array(bytes));
    return Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, '0')).join('');
}

interface PdfObject {
    number: number;
    start: number;
    body: string;
}

function objects(text: string): Map<number, PdfObject> {
    const found = new Map<number, PdfObject>();
    for (const match of text.matchAll(/(\d+)\s+\d+\s+obj\b([\s\S]*?)\bendobj/g)) {
        found.set(Number(match[1]), {
            number: Number(match[1]),
            start: (match.index ?? 0) + match[0].indexOf(match[2]),
            body: match[2],
        });
    }
    return found;
}

/** (ai) A stream object's dictionary and decoded data, or null when it isn't a stream. */
async function streamOf(
    object: PdfObject,
    pdf: Uint8Array,
    every: Map<number, PdfObject>,
): Promise<{ dictionary: string; data: Uint8Array | null } | null> {
    const head = /^([\s\S]*?)\bstream\r?\n/.exec(object.body);
    if (!head) return null;
    const dictionary = head[1];
    const from = object.start + head[0].length;
    const length = /\/Length\s+(\d+)(\s+\d+\s+R)?/.exec(dictionary);
    let size: number | null = null;
    if (length && !length[2]) size = Number(length[1]);
    if (length && length[2]) {
        const referenced = every.get(Number(length[1]))?.body.trim() ?? '';
        if (/^\d+$/.test(referenced)) size = Number(referenced);
    }
    if (size === null) {
        const end = object.body.lastIndexOf('endstream');
        size = Math.max(0, object.start + end - from);
    }
    let data: Uint8Array | null = pdf.subarray(from, from + size);
    if (dictionary.includes('/FlateDecode')) data = await inflate(data);
    return { dictionary, data };
}

/** (ai) A PDF string token, literal "(…)" or hex "<…>", as text. */
function pdfString(token: string): string {
    let bytes: number[];
    if (token.startsWith('<')) {
        bytes = (token.slice(1, -1).match(/../g) ?? []).map((pair) => parseInt(pair, 16));
    } else {
        const inner = token.slice(1, -1).replace(/\\([\\()])/g, '$1');
        bytes = Array.from(inner, (c) => c.charCodeAt(0));
    }
    if (bytes[0] === 0xfe && bytes[1] === 0xff) {
        let out = '';
        for (let i = 2; i + 1 < bytes.length; i += 2) out += String.fromCharCode((bytes[i] << 8) | bytes[i + 1]);
        return out;
    }
    return String.fromCharCode(...bytes);
}

export async function checkPdf(file: ArrayBuffer): Promise<PdfCheck> {
    const pdf = new Uint8Array(file);
    const text = binary(pdf);
    const every = objects(text);

    const names = new Map<number, string>();
    for (const object of every.values()) {
        if (!object.body.includes('/EF') || !object.body.includes('/Filespec')) continue;
        const target = /\/EF\s*<<\s*\/F\s+(\d+)\s+\d+\s+R/.exec(object.body);
        const name = namedString(object.body, 'UF') ?? namedString(object.body, 'F');
        if (target) names.set(Number(target[1]), name ? pdfString(name) : 'attachment');
    }

    const attachments: PdfAttachment[] = [];
    const stated = new Set<string>();
    const records = new Set<string>();
    const signed = new Set<string>();
    const look = (haystack: string) => {
        for (const match of haystack.matchAll(/(?<![\w-])sha256:([0-9a-fA-F]{64})/g))
            stated.add(match[1].toLowerCase());
        for (const match of haystack.matchAll(/record-sha256:([0-9a-fA-F]{64})/g)) records.add(match[1].toLowerCase());
        for (const match of haystack.matchAll(/signed-sha256:([0-9a-fA-F]{64})/g)) signed.add(match[1].toLowerCase());
    };
    const found: { name: string; data: Uint8Array }[] = [];
    look(text);
    for (const object of every.values()) {
        const stream = await streamOf(object, pdf, every);
        if (!stream?.data) continue;
        if (stream.dictionary.includes('/EmbeddedFile')) {
            found.push({ name: names.get(object.number) ?? `attachment ${object.number}`, data: stream.data });
        } else if (stream.dictionary.includes('/FlateDecode')) {
            look(binary(stream.data));
        }
    }

    for (const { name, data } of found) {
        const text = binary(data);
        const names = [...stated].filter((hash) => text.includes(hash));
        attachments.push({
            name,
            bytes: data.length,
            hash: await sha256(data),
            names,
            signed: names.length > 0 ? await seal(names[0], new TextDecoder().decode(data)) : null,
        });
    }

    let printed: PdfCheck['printed'] = null;
    let older = false;
    let standard: string | null = null;
    const textAttachment = attachments.find((attachment) => stated.has(attachment.hash));
    if (textAttachment) {
        const source = found.find((each) => each.name === textAttachment.name);
        const words = await pageWords(pdf, text, every);
        if (source) {
            const block = standardTerms(new TextDecoder().decode(source.data));
            if (block !== null) standard = await sha256(new TextEncoder().encode(block));
        }
        if (source && words) {
            const result = compare(new TextDecoder().decode(source.data), words);
            printed = result.difference ?? 'same';
            older = result.older;
        }
    }

    const agreement = found
        .map((each) => new TextDecoder().decode(each.data))
        .find((decoded) => decoded.startsWith('# '));
    return {
        attachments,
        stated: [...stated],
        records: [...records],
        signed: [...signed],
        printed,
        older,
        standard,
        text: agreement ?? null,
        signers: (() => {
            const record = found.find((each) => records.has(attachments.find((a) => a.name === each.name)?.hash ?? ''));
            return record ? recordSigners(new TextDecoder().decode(record.data)) : [];
        })(),
    };
}

const CHANGES_INTRO = 'Changes. Where they conflict, these Changes control over the Cover Page and the Standard Terms.';
const FOOTER_BAND = 740;
const PART_LABEL_SIZE = 7.5;
const PART_LABEL = /^(COVER PAGE|CHANGES|STANDARD TERMS|TERMS|CHANGED BY CHANGE [0-9]+(, CHANGE [0-9]+)*)$/;
const PAGE_HEADING_SIZE = 16;

/** (ai) A ToUnicode CMap as glyph code → text. */
function unicodeMap(cmap: string): Map<number, string> {
    const found = new Map<number, string>();
    const utf16 = (hex: string) => {
        let out = '';
        for (let i = 0; i + 3 < hex.length; i += 4) out += String.fromCharCode(parseInt(hex.slice(i, i + 4), 16));
        return out;
    };
    for (const block of cmap.matchAll(/beginbfchar([\s\S]*?)endbfchar/g)) {
        for (const pair of block[1].matchAll(/<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]*)>/g)) {
            found.set(parseInt(pair[1], 16), utf16(pair[2]));
        }
    }
    for (const block of cmap.matchAll(/beginbfrange([\s\S]*?)endbfrange/g)) {
        for (const range of block[1].matchAll(/<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>\s*<([0-9A-Fa-f]+)>/g)) {
            const first = parseInt(range[3], 16);
            for (let code = parseInt(range[1], 16); code <= parseInt(range[2], 16); code++) {
                found.set(code, String.fromCharCode(first + code - parseInt(range[1], 16)));
            }
        }
    }
    return found;
}

/**
 * (ai) The PDF string token starting at `at` (after any spaces): a literal "(…)", whose balanced parentheses need no
 * escape (so a glyph code that happens to be "(" or ")" must not end it early: a tester's signed copy lost "hird-Party"
 * that way), or a hex "<…>". Null if neither.
 */
function stringAt(data: string, at: number): string | null {
    while (at < data.length && /\s/.test(data[at])) at++;
    if (data[at] === '<' && data[at + 1] !== '<') {
        const end = data.indexOf('>', at);
        return end === -1 ? null : data.slice(at, end + 1);
    }
    if (data[at] !== '(') return null;
    let depth = 0;
    for (let i = at; i < data.length; i++) {
        if (data[i] === '\\') {
            i++;
            continue;
        }
        if (data[i] === '(') depth++;
        else if (data[i] === ')' && --depth === 0) return data.slice(at, i + 1);
    }
    return null;
}

/** (ai) Every PDF string token in `data`, in order. */
function strings(data: string): string[] {
    const found: string[] = [];
    for (let i = 0; i < data.length;) {
        if (data[i] === '(' || (data[i] === '<' && data[i + 1] !== '<')) {
            const token = stringAt(data, i);
            if (token === null) break;
            found.push(token);
            i += token.length;
        } else i += data[i] === '<' ? 2 : 1;
    }
    return found;
}

/** (ai) The string value of `/Key` in a dictionary, or null. */
function namedString(body: string, key: string): string | null {
    for (const match of body.matchAll(new RegExp(`/${key}(?![\\w])`, 'g'))) {
        const token = stringAt(body, (match.index ?? 0) + match[0].length);
        if (token !== null) return token;
    }
    return null;
}

/** (ai) A PDF literal string "(…)" as byte values, with its escapes undone. */
function literal(token: string): number[] {
    const inner = token.slice(1, -1);
    const out: number[] = [];
    const escapes: Record<string, number> = { n: 10, r: 13, t: 9, b: 8, f: 12 };
    for (let at = 0; at < inner.length;) {
        const c = inner[at];
        if (c === '\\' && at + 1 < inner.length) {
            const digits = /^[0-7]{1,3}/.exec(inner.slice(at + 1, at + 4));
            if (digits) {
                out.push(parseInt(digits[0], 8) & 0xff);
                at += 1 + digits[0].length;
                continue;
            }
            const next = inner[at + 1];
            out.push(escapes[next] ?? next.charCodeAt(0));
            at += 2;
            continue;
        }
        out.push(c.charCodeAt(0));
        at += 1;
    }
    return out;
}

/** (ai) The words drawn on the agreement's pages, in order: no footers, and nothing from the Signatures page on. */
async function pageWords(pdf: Uint8Array, text: string, every: Map<number, PdfObject>): Promise<string[] | null> {
    const root = /\/Type\s*\/Pages\b[\s\S]*?\/Kids\s*\[([^\]]*)\]/.exec(text);
    if (!root) return null;
    const words: string[] = [];
    for (const ref of root[1].matchAll(/(\d+)\s+\d+\s+R/g)) {
        const page = every.get(Number(ref[1]))?.body ?? '';
        const resources = /\/Resources\s+(\d+)\s+\d+\s+R/.exec(page);
        const fontsDict = resources ? (every.get(Number(resources[1]))?.body ?? '') : page;
        const fonts = new Map<string, Map<number, string>>();
        for (const font of fontsDict.matchAll(/\/(\w+)\s+(\d+)\s+\d+\s+R/g)) {
            const body = every.get(Number(font[2]))?.body ?? '';
            const toUnicode = /\/ToUnicode\s+(\d+)\s+\d+\s+R/.exec(body);
            const object = toUnicode ? every.get(Number(toUnicode[1])) : undefined;
            const stream = object ? await streamOf(object, pdf, every) : null;
            if (stream?.data) fonts.set(font[1], unicodeMap(binary(stream.data)));
        }
        const contents = /\/Contents\s+(\d+)\s+\d+\s+R/.exec(page);
        const object = contents ? every.get(Number(contents[1])) : undefined;
        const stream = object ? await streamOf(object, pdf, every) : null;
        if (!stream?.data) continue;
        for (const block of binary(stream.data).matchAll(/BT([\s\S]*?)ET/g)) {
            const font = /\/(\w+)\s+([\d.]+)\s+Tf/.exec(block[1]);
            const place = /([-\d.]+)\s+([-\d.]+)\s+Tm/.exec(block[1]);
            if (!font || !place) continue;
            const mapping = fonts.get(font[1]) ?? new Map<number, string>();
            const bytes: number[] = [];
            for (const token of strings(block[1])) {
                if (token.startsWith('<')) {
                    for (const pair of token.slice(1, -1).match(/../g) ?? []) bytes.push(parseInt(pair, 16));
                } else bytes.push(...literal(token));
            }
            let word = '';
            for (let i = 0; i + 1 < bytes.length; i += 2) word += mapping.get((bytes[i] << 8) | bytes[i + 1]) ?? '';
            if (Number(place[2]) >= FOOTER_BAND) continue;
            // (ai) The labels marking the Cover Page, Changes and Standard Terms, and "CHANGED BY CHANGE 1", are layout,
            // not signed words: only these exact labels, at their own size (as check_pdf.py's PART_LABEL).
            if (Number(font[2]) === PART_LABEL_SIZE && PART_LABEL.test(word)) continue;
            if (Number(font[2]) === PAGE_HEADING_SIZE && (word === 'Signatures' || word.startsWith('About')))
                return words;
            words.push(word);
        }
    }
    return words;
}

/** (ai) The attached text against the printed words, spaces removed: the first stretch where they part ways. */
function compare(attached: string, words: string[]): { difference: PrintedDifference | null; older: boolean } {
    const printed = words.join('').replace(/\s+/g, '').replaceAll('notfilledin', '');
    let signed = attached.replace(/^# /gm, '').replace(/\s+/g, '');
    const intro = CHANGES_INTRO.replace(/\s+/g, '');
    const older = signed.includes(intro) && !printed.includes(intro);
    if (older) signed = signed.replace(intro, '');
    if (signed === printed) return { difference: null, older };
    let start = 0;
    while (start < signed.length && start < printed.length && signed[start] === printed[start]) start++;
    let end = 0;
    while (
        end < signed.length - start &&
        end < printed.length - start &&
        signed[signed.length - 1 - end] === printed[printed.length - 1 - end]
    )
        end++;
    const around = (value: string) => value.slice(Math.max(0, start - 24), value.length - end + 24);
    return { difference: { signed: around(signed), printed: around(printed) }, older };
}

/**
 * (ai) Redoes a signature record's seal chain: each signer key is sha256(email); each seal is
 * sha256(previous + "\n" + key + "\n" + time + "\n"), starting from the text fingerprint, in the order they signed.
 * Returns the last seal (the signed fingerprint), or null when the record lists no signers.
 */
export function recordSigners(record: string): { email: string; at: string }[] {
    return record
        .split(/\n(?=\d+\. )/)
        .map((block) => ({
            at: /Signed at:\s+(\d{4}-\d{2}-\d{2}) (\d{2}:\d{2}:\d{2}) UTC/.exec(block),
            email: /Email:\s+(\S+)/.exec(block),
        }))
        .filter((each) => each.at && each.email)
        .map((each) => ({ at: `${each.at![1]}T${each.at![2]}Z`, email: each.email![1].toLowerCase() }))
        .sort((a, b) => (a.at < b.at ? -1 : a.at > b.at ? 1 : 0));
}

async function seal(textFingerprint: string, record: string): Promise<string | null> {
    const hex = async (text: string) => sha256(new TextEncoder().encode(text));
    const signers = recordSigners(record);
    if (signers.length === 0) return null;
    let previous = textFingerprint;
    for (const { at, email } of signers) {
        previous = await hex(`${previous}\n${await hex(email)}\n${at}\n`);
    }
    return previous;
}
