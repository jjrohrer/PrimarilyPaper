import { createContext, useContext, useEffect, useRef, useState } from 'react';

import { touchSession } from '../ui/session';
import type { NetChange } from '../versions/NetChanges';
import { xsrf } from './workingCopy';

/** (ai) Another open editor on this agreement: a teammate's, or this person's own second tab. */
export interface Editing {
    tab: string;
    name: string;
    you: boolean;
    block_id: string | null;
}

/** (ai) What was saved since the version this tab holds, and by whom. */
export interface Elsewhere {
    version_id: string;
    names: string[];
    you: boolean;
    same: boolean;
    changes: NetChange[];
}

const COMPANY_MS = 5_000;
const ALONE_MS = 10_000;
// (ai) Nobody has touched this tab for this long: stop reporting, so an unattended page neither shows someone as
// editing nor keeps their session signed in.
const AWAY_MS = 5 * 60_000;

const Others = createContext<Editing[]>([]);
export const OthersProvider = Others.Provider;

/**
 * (ai) Tells the server this tab is open and which section it's in, and hears who else is and what they saved. Asks
 * every few seconds while the tab is visible and in use, and at once on coming back to it. `idle` false means a save
 * is on its way, when an answer would mistake this tab's own save for someone else's.
 */
export function usePresence({
    agreement,
    section,
    base,
    idle,
    onHeard,
}: {
    agreement: string;
    section: string | null;
    base: () => string;
    idle: () => boolean;
    onHeard: (elsewhere: Elsewhere | null) => void;
}): Editing[] {
    const [people, setPeople] = useState<Editing[]>([]);
    const [tab] = useState(() => crypto.randomUUID());
    const now = useRef({ section, base, idle, onHeard });
    now.current = { section, base, idle, onHeard };
    const askSoon = useRef(() => {});

    useEffect(() => {
        const url = `/agreements/${agreement}/presence/${tab}`;
        let timer: number | undefined;
        let active = Date.now();
        let asking = false;
        let company = false;
        let closed = false;

        const next = (wait = company ? COMPANY_MS : ALONE_MS) => {
            window.clearTimeout(timer);
            if (!closed) timer = window.setTimeout(() => void ask(), wait);
        };
        const present = () => !document.hidden && Date.now() - active < AWAY_MS;
        const ask = async () => {
            if (!present() || asking || !now.current.idle()) return next();
            asking = true;
            const from = now.current.base();
            try {
                const response = await fetch(url, {
                    method: 'PUT',
                    credentials: 'same-origin',
                    headers: { 'Content-Type': 'application/json', Accept: 'application/json', ...xsrf() },
                    body: JSON.stringify({ base_version_id: from, block_id: now.current.section }),
                });
                if (response.ok && !response.redirected) {
                    const heard = (await response.json()) as { people: Editing[]; elsewhere: Elsewhere | null };
                    touchSession();
                    if (closed) return;
                    company = heard.people.length > 0;
                    setPeople((before) =>
                        JSON.stringify(before) === JSON.stringify(heard.people) ? before : heard.people,
                    );
                    // (ai) Saved something here meanwhile: this answer is about the version before it.
                    if (now.current.idle() && now.current.base() === from) now.current.onHeard(heard.elsewhere);
                }
            } catch {
                // (ai) Offline: the save status says so; ask again later.
            } finally {
                asking = false;
                next();
            }
        };
        const leave = () => {
            void fetch(url, {
                method: 'DELETE',
                keepalive: true,
                credentials: 'same-origin',
                headers: { Accept: 'application/json', ...xsrf() },
            }).catch(() => {});
        };
        const used = () => {
            const away = Date.now() - active >= AWAY_MS;
            active = Date.now();
            if (away) next(0);
        };
        const shown = () => {
            if (document.hidden) return leave();
            active = Date.now();
            next(0);
        };

        askSoon.current = () => next(300);
        next(0);
        document.addEventListener('visibilitychange', shown);
        window.addEventListener('pagehide', leave);
        window.addEventListener('focus', shown);
        for (const each of ['keydown', 'pointerdown', 'pointermove', 'wheel']) {
            document.addEventListener(each, used, { passive: true });
        }
        return () => {
            closed = true;
            window.clearTimeout(timer);
            leave();
            document.removeEventListener('visibilitychange', shown);
            window.removeEventListener('pagehide', leave);
            window.removeEventListener('focus', shown);
            for (const each of ['keydown', 'pointerdown', 'pointermove', 'wheel']) {
                document.removeEventListener(each, used);
            }
        };
    }, [agreement, tab]);

    // (ai) Opening or leaving a section is worth telling the others now, not at the next turn.
    const first = useRef(true);
    useEffect(() => {
        if (first.current) first.current = false;
        else askSoon.current();
    }, [section]);

    return people;
}

/** (ai) "Dana Lee is editing", on the section someone else has open. */
export function EditingHere({ id, className = '' }: { id: string; className?: string }) {
    const here = useContext(Others).filter((each) => each.block_id === id);
    if (here.length === 0) return null;
    const who = here.map((each) => (each.you ? 'You (another tab)' : each.name));
    return (
        <span
            data-editing-here
            className={`rounded-full bg-info-soft px-2 py-0.5 text-xs font-medium whitespace-nowrap text-info-ink ring-1 ring-info-line ${className}`}
        >
            {who.join(', ')} {who.length > 1 || here[0].you ? 'are' : 'is'} editing
        </span>
    );
}

/** (ai) Who else has the agreement open, for the page header. Always mounted, so arrivals are spoken. */
export function AlsoEditing({ people, reference }: { people: Editing[]; reference: (id: string) => string | null }) {
    const each = people.map((person) => {
        const where = person.block_id && reference(person.block_id);
        return `${person.you ? 'You, in another tab' : person.name}${where ? ` (${where})` : ''}`;
    });
    const shown = each.length > 3 ? [...each.slice(0, 3), `${each.length - 3} more`] : each;
    return (
        <p role="status" className="max-w-xs text-right text-xs text-info-ink">
            {shown.length > 0 && `Also editing: ${shown.join(', ')}`}
        </p>
    );
}

/** (ai) "Dana Lee", "Dana Lee and you, in another tab", "Someone". */
export function whoSaved({ names, you }: Pick<Elsewhere, 'names' | 'you'>): string {
    const all = [...names, ...(you ? ['you (in another tab)'] : [])];
    if (all.length === 0) return 'Someone';
    const text = all.length === 1 ? all[0] : `${all.slice(0, -1).join(', ')} and ${all[all.length - 1]}`;
    return text.charAt(0).toUpperCase() + text.slice(1);
}
