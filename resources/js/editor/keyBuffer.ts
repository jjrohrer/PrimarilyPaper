/**
 * (ai) Keys pressed while a clause is still opening (the click has landed, the editor hasn't focused yet) used to be
 * dropped, or typed at the click point with ⌘A ignored ("ProdRun 1 replacement text.uction"; editor review ED-3/4).
 * From the click until the clause editor has focus, typing, Backspace and ⌘A are held here; the editor replays them
 * in order once it's ready. Anything else (shortcuts, Escape, Tab) passes through untouched.
 */
export type HeldKey = { kind: 'text'; text: string } | { kind: 'backspace' } | { kind: 'all' };

let held: HeldKey[] | null = null;
let giveUp: number | undefined;

function hold(event: KeyboardEvent) {
    if (!held || event.isComposing) return;
    const mod = event.metaKey || event.ctrlKey;
    if (mod && !event.altKey && event.key.toLowerCase() === 'a') held.push({ kind: 'all' });
    else if (mod || event.altKey) return;
    else if (event.key.length === 1) held.push({ kind: 'text', text: event.key });
    else if (event.key === 'Backspace') held.push({ kind: 'backspace' });
    else return;
    event.preventDefault();
    event.stopPropagation();
}

/** (ai) A clause was clicked open: hold keys until it can take them (or two seconds, if it never opens). */
export function holdKeys() {
    if (!held) window.addEventListener('keydown', hold, true);
    held = held ?? [];
    window.clearTimeout(giveUp);
    giveUp = window.setTimeout(() => releaseKeys(), 2000);
}

/** (ai) The editor has focus: the keys held so far, in order, and keys flow normally again. */
export function releaseKeys(): HeldKey[] {
    window.clearTimeout(giveUp);
    window.removeEventListener('keydown', hold, true);
    const keys = held ?? [];
    held = null;
    return keys;
}
