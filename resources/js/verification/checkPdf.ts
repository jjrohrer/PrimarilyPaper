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

export interface PdfCheck {
    attachments: PdfAttachment[];
    /** (ai) Text fingerprints the PDF states about itself (`sha256:…`, normally exactly one). */
    stated: string[];
    /** (ai) Signature record fingerprints it states (`record-sha256:…`, on a signed copy). */
    records: string[];
    /** (ai) Signed fingerprints it states (`signed-sha256:…`). */
    signed: string[];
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
        const name =
            /\/UF\s*(\((?:\\.|[^\\)])*\)|<[0-9A-Fa-f]*>)/.exec(object.body) ??
            /\/F\s*(\((?:\\.|[^\\)])*\)|<[0-9A-Fa-f]*>)/.exec(object.body);
        if (target) names.set(Number(target[1]), name ? pdfString(name[1]) : 'attachment');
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

    return { attachments, stated: [...stated], records: [...records], signed: [...signed] };
}

/**
 * (ai) Redoes a signature record's seal chain: each signer key is sha256(email); each seal is
 * sha256(previous + "\n" + key + "\n" + time + "\n"), starting from the text fingerprint, in the order they signed.
 * Returns the last seal (the signed fingerprint), or null when the record lists no signers.
 */
async function seal(textFingerprint: string, record: string): Promise<string | null> {
    const hex = async (text: string) => sha256(new TextEncoder().encode(text));
    const signers = record
        .split(/\n(?=\d+\. )/)
        .map((block) => ({
            at: /Signed at:\s+(\d{4}-\d{2}-\d{2}) (\d{2}:\d{2}:\d{2}) UTC/.exec(block),
            email: /Email:\s+(\S+)/.exec(block),
        }))
        .filter((each) => each.at && each.email)
        .map((each) => ({ at: `${each.at![1]}T${each.at![2]}Z`, email: each.email![1].toLowerCase() }))
        .sort((a, b) => (a.at < b.at ? -1 : a.at > b.at ? 1 : 0));
    if (signers.length === 0) return null;
    let previous = textFingerprint;
    for (const { at, email } of signers) {
        previous = await hex(`${previous}\n${await hex(email)}\n${at}\n`);
    }
    return previous;
}
