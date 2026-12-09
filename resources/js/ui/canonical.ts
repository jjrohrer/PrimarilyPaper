/**
 * (ai) The browser's copy of `hashing::canonical` and `hashing::sha256` on the server: line endings to LF, Unicode NFC,
 * trailing spaces trimmed from each line, exactly one final newline. Keep the two in step; `tests/verified_badge_ai.rs`
 * pins the server side to the same sample.
 */
export function canonical(text: string): string {
    const lines = text.replace(/\r\n/g, '\n').replace(/\r/g, '\n').normalize('NFC').split('\n');
    return `${lines
        .map((line) => line.trimEnd())
        .join('\n')
        .replace(/\n+$/, '')}\n`;
}

/** (ai) SHA-256 of a string's UTF-8 bytes as lowercase hex, via Web Crypto. Null where Web Crypto is unavailable. */
export async function sha256Hex(text: string): Promise<string | null> {
    if (!globalThis.crypto?.subtle) return null;
    const digest = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(text));
    return [...new Uint8Array(digest)].map((byte) => byte.toString(16).padStart(2, '0')).join('');
}
