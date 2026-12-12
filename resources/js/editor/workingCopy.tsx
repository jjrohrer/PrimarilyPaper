import { createContext, useContext, useEffect, useMemo, useRef } from 'react';

import { touchSession } from '../ui/session';
import type { Span } from './ClauseEditor';

/** (ai) What someone is typing into one section: its words, and its heading when the section can have one. */
export interface WorkingEdit {
    content: Span[];
    has_heading: boolean;
    heading: string | null;
}

interface Keeper {
    /** (ai) Typing changed in this section: keep it (after a short pause). */
    report: (blockId: string, edit: WorkingEdit) => void;
    /** (ai) The section editor closed: committing saves it as a draft; cancelling drops what was kept. */
    done: (cancelled: boolean) => void;
}

const KeeperContext = createContext<Keeper>({ report: () => {}, done: () => {} });

/** (ai) For the section editors: where to report typing that isn't committed yet. Does nothing outside the editor page. */
export function useKeeper() {
    return useContext(KeeperContext);
}

export const KeeperProvider = KeeperContext.Provider;

function xsrf(): Record<string, string> {
    const token = document.cookie.match(/(?:^|; )XSRF-TOKEN=([^;]*)/)?.[1];
    return token ? { 'X-XSRF-TOKEN': decodeURIComponent(token) } : {};
}

/**
 * (ai) The editor page's safety net: typing inside a section is sent to the server a moment after each pause and
 * overwrites what was kept before, so a closed tab or a crash doesn't lose it. It is not a draft or a version:
 * nobody else sees it, and it's dropped once the edit is committed. `base` is the draft the typing started from.
 */
export function useWorkingCopy(agreement: string, base: () => string): Keeper {
    const url = `/agreements/${agreement}/working-copy`;
    const pending = useRef<{ blockId: string; edit: WorkingEdit } | null>(null);
    const timer = useRef<number | undefined>(undefined);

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
            // (ai) The server saw a signed-in request, so the session was renewed (the sign-out warning counts it).
            .then((response) => response.ok && touchSession())
            .catch(() => {
                // (ai) Best effort: the next pause tries again, and committing the edit saves it properly anyway.
            });
    };
    const sendRef = useRef(send);
    sendRef.current = send;

    // (ai) Closing the tab mid-sentence: send what's waiting at once.
    useEffect(() => {
        const leaving = () => sendRef.current(true);
        window.addEventListener('pagehide', leaving);
        return () => window.removeEventListener('pagehide', leaving);
    }, []);

    return useMemo(
        () => ({
            report: (blockId, edit) => {
                pending.current = { blockId, edit };
                window.clearTimeout(timer.current);
                timer.current = window.setTimeout(() => sendRef.current(), 1500);
            },
            done: (cancelled) => {
                window.clearTimeout(timer.current);
                pending.current = null;
                if (cancelled) {
                    void fetch(url, {
                        method: 'DELETE',
                        credentials: 'same-origin',
                        headers: { Accept: 'application/json', ...xsrf() },
                    }).catch(() => {});
                }
            },
        }),
        [url],
    );
}
