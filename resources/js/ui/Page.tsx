import { Link, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';

import { Toast } from './Toast';
import type { SharedProps } from './types';
import { Wordmark } from './Wordmark';

interface Props {
    title: string;
    eyebrow?: string;
    aside?: ReactNode;
    children: ReactNode;
}

/**
 * (ai) The frame every signed-in screen sits in: the app bar (navigation, current team, inbox, account menu), a
 * floating note after actions, then one title with an optional line above it and an optional block beside it.
 */
export function Page({ title, eyebrow, aside, children }: Props) {
    const { viewer, current_team, teams, inbox_unread } = usePage<SharedProps>().props;

    return (
        <div className="min-h-screen bg-paper text-ink">
            {viewer && (
                <nav className="border-b border-line-soft bg-surface">
                    <div className="mx-auto flex max-w-6xl items-center gap-x-3 px-4 py-3 text-sm sm:gap-x-5 sm:px-6">
                        <Wordmark href="/agreements" />
                        <Link href="/agreements" className="text-ink-2 hover:text-ink">
                            Agreements
                        </Link>
                        {/* (ai) On a phone, Teams and Admin move into the account menu so the bar stays one line. */}
                        <Link href="/teams" className="hidden text-ink-2 hover:text-ink sm:inline">
                            Teams
                        </Link>
                        {viewer.is_admin && (
                            <Link href="/admin/users" className="hidden text-ink-2 hover:text-ink sm:inline">
                                Admin
                            </Link>
                        )}
                        <div className="ml-auto flex min-w-0 items-center gap-3 sm:gap-4">
                            {current_team && teams.length > 1 && <TeamChip name={current_team.name} />}
                            <InboxBell unread={inbox_unread} />
                            <AccountMenu name={viewer.name} canSwitch={teams.length > 1} admin={viewer.is_admin} />
                        </div>
                    </div>
                </nav>
            )}
            <Toast />
            <div className="mx-auto max-w-6xl px-4 py-8 sm:px-6">
                <header className="mb-8 flex flex-wrap items-start justify-between gap-6 border-b border-line-soft pb-6">
                    <div className="min-w-0">
                        {eyebrow && <p className="text-sm text-ink-3">{eyebrow}</p>}
                        <h1 className="mt-1 text-3xl font-semibold tracking-tight">{title}</h1>
                    </div>
                    {aside}
                </header>
                {children}
            </div>
        </div>
    );
}

/** (ai) The bell: opens the inbox. A small count shows unread notes; nothing shows when there are none. */
function InboxBell({ unread }: { unread: number }) {
    const label = unread > 0 ? `Inbox, ${unread} unread` : 'Inbox';

    return (
        <Link href="/inbox" aria-label={label} title={label} className="relative text-ink-2 hover:text-ink">
            <svg aria-hidden viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className="size-5">
                <path d="M10 3a4.5 4.5 0 0 0-4.5 4.5v2.4c0 .8-.3 1.6-.8 2.2L4 13h12l-.7-.9a3.5 3.5 0 0 1-.8-2.2V7.5A4.5 4.5 0 0 0 10 3Z" />
                <path d="M8.2 15.5a1.9 1.9 0 0 0 3.6 0" strokeLinecap="round" />
            </svg>
            {unread > 0 && (
                <span className="absolute -top-1.5 -right-2 min-w-4 rounded-full bg-accent px-1 text-center text-xs leading-4 font-semibold text-on-action tabular-nums">
                    {unread > 9 ? '9+' : unread}
                </span>
            )}
        </Link>
    );
}

/**
 * (ai) Which team you're working in, in the top bar, when you belong to more than one: agreements, tokens and
 * invitations all belong to it, so it should never be a guess. Clicking it goes to Switch team.
 */
function TeamChip({ name }: { name: string }) {
    return (
        <Link
            href="/switch-team"
            title={`Working in ${name}. Switch team`}
            className="flex max-w-28 items-center gap-1.5 rounded-full sm:max-w-48 bg-accent-soft px-2.5 py-1 text-xs font-medium text-accent-strong ring-1 ring-accent-line hover:bg-accent-line/40"
        >
            <svg
                aria-hidden
                viewBox="0 0 20 20"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.6"
                className="size-3.5 shrink-0"
            >
                <circle cx="7" cy="7" r="2.5" />
                <circle cx="13.5" cy="8" r="2" />
                <path
                    d="M2.5 16c.5-2.5 2.3-4 4.5-4s4 1.5 4.5 4M11.5 13c.6-.7 1.2-1 2-1 1.8 0 3.2 1.2 3.6 3.5"
                    strokeLinecap="round"
                />
            </svg>
            <span className="sr-only">Team: </span>
            <span className="truncate">{name}</span>
        </Link>
    );
}

/** (ai) Your name opens a small menu, like Jutly's: Profile, Switch team (with more than one team), Sign out. */
function AccountMenu({ name, canSwitch, admin }: { name: string; canSwitch: boolean; admin: boolean }) {
    const [open, setOpen] = useState(false);
    const box = useRef<HTMLDivElement>(null);
    useEffect(() => {
        if (!open) return;
        const close = (event: MouseEvent | KeyboardEvent) => {
            if (event instanceof KeyboardEvent ? event.key === 'Escape' : !box.current?.contains(event.target as Node))
                setOpen(false);
        };
        document.addEventListener('mousedown', close);
        document.addEventListener('keydown', close);
        return () => {
            document.removeEventListener('mousedown', close);
            document.removeEventListener('keydown', close);
        };
    }, [open]);
    const item = 'block w-full px-3 py-1.5 text-left text-ink-2 hover:bg-surface-muted';

    return (
        <div ref={box} className="relative">
            <button
                type="button"
                aria-haspopup="menu"
                aria-expanded={open}
                onClick={() => setOpen(!open)}
                className="flex min-w-0 items-center gap-1 text-ink-2 hover:text-ink"
            >
                <span className="max-w-24 truncate sm:max-w-none">{name}</span>
                <svg aria-hidden viewBox="0 0 20 20" fill="currentColor" className="size-4">
                    <path d="M5.2 7.7a.75.75 0 0 1 1.06.02L10 11.6l3.74-3.88a.75.75 0 1 1 1.08 1.04l-4.28 4.44a.75.75 0 0 1-1.08 0L5.18 8.76a.75.75 0 0 1 .02-1.06Z" />
                </svg>
            </button>
            {open && (
                <div
                    role="menu"
                    className="absolute right-0 z-30 mt-2 w-44 rounded-md border border-line-soft bg-surface py-1 text-sm shadow-pop"
                >
                    <Link role="menuitem" href="/profile" className={item} onClick={() => setOpen(false)}>
                        Profile
                    </Link>
                    <Link role="menuitem" href="/teams" className={`${item} sm:hidden`} onClick={() => setOpen(false)}>
                        Teams
                    </Link>
                    {admin && (
                        <Link
                            role="menuitem"
                            href="/admin/users"
                            className={`${item} sm:hidden`}
                            onClick={() => setOpen(false)}
                        >
                            Admin
                        </Link>
                    )}
                    {canSwitch && (
                        <Link role="menuitem" href="/switch-team" className={item} onClick={() => setOpen(false)}>
                            Switch team
                        </Link>
                    )}
                    <Link
                        role="menuitem"
                        href="/logout"
                        method="post"
                        as="button"
                        className={`${item} border-t border-line-soft`}
                    >
                        Sign out
                    </Link>
                </div>
            )}
        </div>
    );
}
