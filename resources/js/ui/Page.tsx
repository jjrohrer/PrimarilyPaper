import { Head, Link, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';

import { LinkButton } from './Button';
import { SessionTimer } from './SessionTimer';
import { Toast } from './Toast';
import type { SharedProps } from './types';
import { WorkspaceBar } from './WorkspaceBar';
import { Wordmark } from './Wordmark';

interface Props {
    title: string;
    eyebrow?: string;
    aside?: ReactNode;
    /** (ai) The whole width of the window, for two things side by side. */
    wide?: boolean;
    children: ReactNode;
}

/**
 * (ai) The frame every signed-in screen sits in: the app bar (navigation, current team, inbox, account menu), a
 * floating note after actions, then one title with an optional line above it and an optional block beside it.
 */
export function Page({ title, eyebrow, aside, wide = false, children }: Props) {
    const { viewer, current_team, teams, inbox_unread, session_minutes, workspace } = usePage<SharedProps>().props;
    // (ai) Agreements means this engagement's while working in one; the bar below leads out to all of them.
    const home = workspace?.engagement ? `/engagements/${workspace.engagement.id}` : '/agreements';

    return (
        <div className="min-h-screen bg-paper text-ink">
            <Head title={eyebrow && eyebrow !== title ? `${title} · ${eyebrow}` : title} />
            <SkipLink />
            {viewer && session_minutes > 0 && <SessionTimer minutes={session_minutes} />}
            {viewer && (
                <header className="border-b border-line-soft bg-surface">
                    <nav
                        aria-label="Main"
                        className="mx-auto flex max-w-6xl items-center gap-x-3 px-4 py-3 text-sm sm:gap-x-5 sm:px-6"
                    >
                        <Wordmark href={home} />
                        {/* (ai) On a phone the wordmark is the way to Agreements, and Teams, Verify and Admin move into the
                            account menu, so the bar fits 320px without scrolling sideways (A11Y-9). */}
                        <Link href={home} className="hidden text-ink-2 hover:text-ink sm:inline">
                            Agreements
                        </Link>
                        <Link href="/teams" className="hidden text-ink-2 hover:text-ink sm:inline">
                            Teams
                        </Link>
                        <Link href="/verify" className="hidden text-ink-2 hover:text-ink sm:inline">
                            Verify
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
                    </nav>
                </header>
            )}
            {viewer && workspace && <WorkspaceBar engagement={workspace.engagement} wide={wide} />}
            {!viewer && <PublicHeader />}
            <Toast />
            <main
                id="main"
                tabIndex={-1}
                className={`mx-auto px-4 py-8 outline-none sm:px-6 ${wide ? '' : 'max-w-6xl'}`}
            >
                <div className="mb-8 flex flex-wrap items-start justify-between gap-6 border-b border-line-soft pb-6">
                    <div className="min-w-0">
                        {eyebrow && <p className="text-sm text-ink-3">{eyebrow}</p>}
                        <h1 className="mt-1 text-3xl font-semibold tracking-tight break-words">{title}</h1>
                    </div>
                    {aside && <div data-page-aside>{aside}</div>}
                </div>
                {children}
            </main>
        </div>
    );
}

/**
 * (ai) Signed out (a signer from an email link, someone checking a copy): the same bar as the home page, so the brand
 * sits where it does everywhere else instead of inside the content.
 */
function PublicHeader() {
    return (
        <header className="border-b border-line-soft bg-surface">
            <nav
                aria-label="Main"
                className="mx-auto flex max-w-6xl flex-wrap items-center gap-x-4 gap-y-2 px-4 py-3 text-sm sm:px-6"
            >
                <Wordmark />
                <div className="ml-auto flex items-center gap-4">
                    <Link href="/login" className="text-ink-2 hover:text-ink">
                        Sign in
                    </Link>
                    <LinkButton href="/register">Create an account</LinkButton>
                </div>
            </nav>
        </header>
    );
}

/** (ai) The first stop for keyboard users: jumps past the app bar to the page's content. */
export function SkipLink() {
    return (
        <a
            href="#main"
            className="sr-only focus:not-sr-only focus:absolute focus:top-2 focus:left-2 focus:z-50 focus:rounded-md focus:bg-surface focus:px-3 focus:py-2 focus:text-sm focus:font-medium focus:text-ink focus:shadow-pop focus:outline-2 focus:outline-accent"
        >
            Skip to content
        </a>
    );
}

/** (ai) The bell: opens the inbox. A small count shows unread notes; nothing shows when there are none. */
function InboxBell({ unread }: { unread: number }) {
    const label = unread > 0 ? `Inbox, ${unread} unread` : 'Inbox';

    return (
        <Link
            href="/inbox"
            aria-label={label}
            title={label}
            className="relative inline-flex min-h-6 min-w-6 items-center justify-center text-ink-2 hover:text-ink"
        >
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
            className="flex max-w-24 items-center gap-1.5 rounded-full sm:max-w-48 bg-accent-soft px-2.5 py-1 text-xs font-medium text-accent-strong ring-1 ring-accent-line hover:bg-accent-line/40"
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

/**
 * (ai) Your name opens a small list of links, like Jutly's: Profile, Switch team (with more than one team), Sign out.
 * It's a disclosure, not an ARIA menu (A11Y-11): Tab moves through the links, and Escape closes it and puts focus
 * back on the button. On a phone only the icon shows; the name stays for screen readers.
 */
function AccountMenu({ name, canSwitch, admin }: { name: string; canSwitch: boolean; admin: boolean }) {
    const [open, setOpen] = useState(false);
    const box = useRef<HTMLDivElement>(null);
    const button = useRef<HTMLButtonElement>(null);
    useEffect(() => {
        if (!open) return;
        const click = (event: MouseEvent) => {
            if (!box.current?.contains(event.target as Node)) setOpen(false);
        };
        const key = (event: KeyboardEvent) => {
            if (event.key !== 'Escape') return;
            setOpen(false);
            button.current?.focus();
        };
        const leave = (event: FocusEvent) => {
            if (!box.current?.contains(event.relatedTarget as Node)) setOpen(false);
        };
        const container = box.current;
        document.addEventListener('mousedown', click);
        document.addEventListener('keydown', key);
        container?.addEventListener('focusout', leave);
        return () => {
            document.removeEventListener('mousedown', click);
            document.removeEventListener('keydown', key);
            container?.removeEventListener('focusout', leave);
        };
    }, [open]);
    const item = 'block w-full px-3 py-1.5 text-left text-ink-2 hover:bg-surface-muted';

    return (
        <div ref={box} className="relative">
            <button
                ref={button}
                type="button"
                aria-expanded={open}
                aria-controls="account-links"
                onClick={() => setOpen(!open)}
                className="flex min-h-6 min-w-0 items-center gap-1 text-ink-2 hover:text-ink"
            >
                <svg
                    aria-hidden
                    viewBox="0 0 20 20"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.6"
                    className="size-5 sm:hidden"
                >
                    <circle cx="10" cy="7" r="3" />
                    <path d="M4 16.5c.8-3 3.2-4.5 6-4.5s5.2 1.5 6 4.5" strokeLinecap="round" />
                </svg>
                <span className="sr-only sm:not-sr-only sm:max-w-none sm:truncate">{name}</span>
                <svg aria-hidden viewBox="0 0 20 20" fill="currentColor" className="size-4">
                    <path d="M5.2 7.7a.75.75 0 0 1 1.06.02L10 11.6l3.74-3.88a.75.75 0 1 1 1.08 1.04l-4.28 4.44a.75.75 0 0 1-1.08 0L5.18 8.76a.75.75 0 0 1 .02-1.06Z" />
                </svg>
            </button>
            {open && (
                <div
                    id="account-links"
                    className="absolute right-0 z-30 mt-2 w-44 rounded-md border border-line-soft bg-surface py-1 text-sm shadow-pop"
                >
                    <Link href="/profile" className={item} onClick={() => setOpen(false)}>
                        Profile
                    </Link>
                    <Link href="/teams" className={`${item} sm:hidden`} onClick={() => setOpen(false)}>
                        Teams
                    </Link>
                    <Link href="/verify" className={`${item} sm:hidden`} onClick={() => setOpen(false)}>
                        Verify
                    </Link>
                    {admin && (
                        <Link href="/admin/users" className={`${item} sm:hidden`} onClick={() => setOpen(false)}>
                            Admin
                        </Link>
                    )}
                    {canSwitch && (
                        <Link href="/switch-team" className={item} onClick={() => setOpen(false)}>
                            Switch team
                        </Link>
                    )}
                    <Link href="/logout" method="post" as="button" className={`${item} border-t border-line-soft`}>
                        Sign out
                    </Link>
                </div>
            )}
        </div>
    );
}
