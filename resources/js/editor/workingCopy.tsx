import { createContext, useContext, useEffect, useMemo, useRef } from 'react';

import { touchSession } from '../ui/session';
import type { Span } from './ClauseEditor';

/** (ai) What someone is typing into one section: its words, and its heading when the section can have one. */
export interface WorkingEdit {
    content: Span[];
    has_heading: boolean;
    heading: string | null;
}

/** (ai) Where a section sits: its parent clause (null at the top level) and the section before it (null if first). */
export interface Place {
    parent: string | null;
    after: string | null;
}

/** (ai) This browser's copy of typing in an open section, with where that section sits. */
export interface KeptTyping {
    base: string;
    blockId: string;
    edit: WorkingEdit;
    place?: Place;
    saved_at?: string;
}

interface Keeper {
    /** (ai) Typing changed in this section: keep it (after a short pause). `place` locates a section the server may
     * not have yet (one added just now), so it can be put back where it was typed. */
    report: (blockId: string, edit: WorkingEdit, place?: Place) => void;
    /** (ai) The section editor closed: committing saves it as a draft; cancelling drops what was kept. */
    done: (cancelled: boolean) => void;
    /** (ai) A section was opened for editing, or (null) closed: others are told where this person is. */
    open: (blockId: string | null) => void;
}

const KeeperContext = createContext<Keeper>({ report: () => {}, done: () => {}, open: () => {} });

/** (ai) For the section editors: where to report typing that isn't committed yet. Does nothing outside the editor page. */
export function useKeeper() {
    return useContext(KeeperContext);
}

export const KeeperProvider = KeeperContext.Provider;

export function xsrf(): Record<string, string> {
    const token = document.cookie.match(/(?:^|; )XSRF-TOKEN=([^;]*)/)?.[1];
    return token ? { 'X-XSRF-TOKEN': decodeURIComponent(token) } : {};
}

/** (ai) Where typing in an open section stands: not yet sent, on the server, or not sent (offline or an error). */
export type TypingState = 'idle' | 'pending' | 'kept' | 'failed';

/** (ai) This browser's copy of typing in an open section, kept on every keystroke pause until the section closes. A
 * reload reads it at once (the server's copy can still be on its way), and a reload while offline doesn't lose it. */
export function typingKey(agreement: string) {
    return `editor-typing:${agreement}`;
}

/**
 * (ai) This browser's copy of typing. Kept per tab (sessionStorage) on every pause, so a reload of this tab puts it back
 * while another tab open on the agreement doesn't take it over; kept browser-wide (localStorage) only while sending
 * fails, so a reload while offline doesn't lose it either. Null clears both.
 */
function remember(key: string, value: unknown, everywhere = false) {
    try {
        if (value === null) {
            window.localStorage.removeItem(key);
            window.sessionStorage.removeItem(key);
            return;
        }
        window.sessionStorage.setItem(key, JSON.stringify(value));
        if (everywhere) window.localStorage.setItem(key, JSON.stringify(value));
    } catch {
        // (ai) Storage refused (private window): the on-screen warning still says it isn't saved.
    }
}

/** (ai) Takes this browser's kept typing for an agreement: this tab's copy first, else one kept while offline. */
export function takeKeptTyping(agreement: string): KeptTyping | null {
    const key = typingKey(agreement);
    try {
        const kept = window.sessionStorage.getItem(key) ?? window.localStorage.getItem(key);
        window.sessionStorage.removeItem(key);
        window.localStorage.removeItem(key);
        return JSON.parse(kept ?? 'null');
    } catch {
        return null;
    }
}

/**
 * (ai) The editor page's safety net: typing inside a section is sent to the server a moment after each pause and
 * overwrites what was kept before, so a closed tab or a crash doesn't lose it. It is not a draft or a version:
 * nobody else sees it, and it's dropped once the edit is committed. `base` is the draft the typing started from.
 */
export function useWorkingCopy(
    agreement: string,
    base: () => string,
    onState: (state: TypingState) => void = () => {},
    onOpen: (blockId: string | null) => void = () => {},
): Keeper {
    const url = `/agreements/${agreement}/working-copy`;
    const pending = useRef<{ blockId: string; edit: WorkingEdit; place?: Place } | null>(null);
    const timer = useRef<number | undefined>(undefined);
    const failing = useRef(false);
    const stateRef = useRef(onState);
    stateRef.current = onState;
    const openRef = useRef(onOpen);
    openRef.current = onOpen;

    // (ai) Not sent: keep it to send again (unless newer typing replaced it), here and in this browser's storage.
    const failed = (next: { blockId: string; edit: WorkingEdit; place?: Place }) => {
        pending.current = pending.current ?? next;
        failing.current = true;
        remember(typingKey(agreement), { ...pending.current, base: base(), saved_at: new Date().toISOString() }, true);
        stateRef.current('failed');
    };

    const send = (keepalive = false) => {
        window.clearTimeout(timer.current);
        const next = pending.current;
        if (!next) return;
        pending.current = null;
        void fetch(url, {
            method: 'PUT',
            keepalive,
            credentials: 'same-origin',
            headers: { 'Content-Type': 'application/json', Accept: 'application/json', ...xsrf() },
            body: JSON.stringify({ base_version_id: base(), block_id: next.blockId, edit: JSON.stringify(next.edit) }),
        })
            .then((response) => {
                if (!response.ok) return failed(next);
                // (ai) The server saw a signed-in request, so the session was renewed (the sign-out warning counts).
                touchSession();
                failing.current = false;
                if (!pending.current) stateRef.current('kept');
            })
            .catch(() => failed(next));
    };
    const sendRef = useRef(send);
    sendRef.current = send;

    // (ai) Back online, or every ten seconds while failing: try again.
    useEffect(() => {
        const retry = () => failing.current && sendRef.current();
        window.addEventListener('online', retry);
        const every = window.setInterval(retry, 10000);
        return () => {
            window.removeEventListener('online', retry);
            window.clearInterval(every);
        };
    }, []);

    // (ai) Closing the tab mid-sentence: send what's waiting at once.
    useEffect(() => {
        const leaving = () => sendRef.current(true);
        window.addEventListener('pagehide', leaving);
        return () => window.removeEventListener('pagehide', leaving);
    }, []);

    return useMemo(
        () => ({
            open: (blockId) => openRef.current(blockId),
            report: (blockId, edit, place) => {
                pending.current = { blockId, edit, place };
                window.clearTimeout(timer.current);
                remember(
                    typingKey(agreement),
                    { blockId, edit, place, base: base(), saved_at: new Date().toISOString() },
                    failing.current,
                );
                stateRef.current(failing.current ? 'failed' : 'pending');
                timer.current = window.setTimeout(() => sendRef.current(), 1500);
            },
            done: (cancelled) => {
                window.clearTimeout(timer.current);
                pending.current = null;
                failing.current = false;
                // (ai) Closing the section hands its text to the draft save, which keeps its own copy if that fails.
                remember(typingKey(agreement), null);
                stateRef.current('idle');
                if (cancelled) {
                    void fetch(url, {
                        method: 'DELETE',
                        credentials: 'same-origin',
                        headers: { Accept: 'application/json', ...xsrf() },
                    }).catch(() => {});
                }
            },
        }),
        [url, agreement],
    );
}
