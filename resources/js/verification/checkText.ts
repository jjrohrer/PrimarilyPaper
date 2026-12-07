/**
 * (ai) The same canonical form the server hashes (`hashing::canonical`): line endings as \n, Unicode NFC, no
 * trailing spaces on any line, and exactly one newline at the end. So a pasted copy checks out, not only the file.
 */
export function canonical(text: string): string {
    const normalized = text.replace(/\r\n/g, '\n').replace(/\r/g, '\n').normalize('NFC');
    const lines = normalized.split('\n').map((line) => line.replace(/\s+$/u, ''));
    return `${lines.join('\n').replace(/\n+$/, '')}\n`;
}

/** (ai) SHA-256 of the canonical text, as lowercase hex, computed in this browser: the text never leaves it. */
export async function sha256(text: string): Promise<string> {
    const bytes = new TextEncoder().encode(canonical(text));
    const digest = await crypto.subtle.digest('SHA-256', bytes);
    return Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, '0')).join('');
}
