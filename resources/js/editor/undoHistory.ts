import { canonical, type Block } from './AgreementEditor';

/** (ai) One undoable change to the agreement: the tree before it (or after it, once undone) and what it was. */
export interface Change {
    blocks: Block[];
    message: string;
    moved?: string | null;
}

interface Kept {
    /** (ai) The tree the history leads to. It is only offered for exactly that tree. */
    tree: string;
    past: Change[];
    future: Change[];
}

const KEEP = 50;
const keyOf = (agreement: string) => `editor-undo:${agreement}`;

/**
 * (ai) Undo survives a reload: each tab keeps its last changes (sessionStorage) with the text they lead to. If that text
 * has moved on since (someone else saved), the history is dropped, or undoing would take their edits out too.
 */
export function keepHistory(agreement: string, now: Block[], past: Change[], future: Change[]) {
    const tree = canonical(now);
    for (let keep = KEEP; keep >= 1; keep = Math.floor(keep / 2)) {
        try {
            const kept: Kept = { tree, past: past.slice(-keep), future: future.slice(-keep) };
            window.sessionStorage.setItem(keyOf(agreement), JSON.stringify(kept));
            return;
        } catch {
            // (ai) Too big for the browser's storage: keep fewer.
        }
    }
    try {
        window.sessionStorage.removeItem(keyOf(agreement));
    } catch {
        // (ai) Storage refused: undo then lasts until the page is reloaded.
    }
}

export function readHistory(agreement: string, now: Block[]): { past: Change[]; future: Change[] } {
    try {
        const kept = JSON.parse(window.sessionStorage.getItem(keyOf(agreement)) ?? 'null') as Kept | null;
        if (kept?.tree === canonical(now)) return { past: kept.past, future: kept.future };
    } catch {
        // (ai) Unreadable: start afresh.
    }
    return { past: [], future: [] };
}

/** (ai) Adds a change made outside the block editor (typing put back after a reload) to the kept history. */
export function noteChange(agreement: string, before: Block[], after: Block[], message: string) {
    const { past } = readHistory(agreement, before);
    keepHistory(agreement, after, [...past, { blocks: before, message }], []);
}
