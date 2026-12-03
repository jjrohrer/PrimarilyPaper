import { Link, router, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { StatusBanner } from './StatusBanner';
import type { SharedProps } from './types';
import { Wordmark } from './Wordmark';

interface Props {
    title: string;
    eyebrow?: string;
    aside?: ReactNode;
    children: ReactNode;
}

/**
 * (ai) The frame every signed-in screen sits in: the app bar (navigation, team switcher, sign out), the
 * status banner, then one title with an optional line above it and an optional block beside it.
 */
export function Page({ title, eyebrow, aside, children }: Props) {
    const { status, warning, viewer, current_team, teams, inbox_unread } = usePage<SharedProps>().props;

    return (
        <div className="min-h-screen bg-stone-50 text-stone-900">
            {viewer && (
                <nav className="border-b border-stone-200 bg-white">
                    <div className="mx-auto flex max-w-6xl flex-wrap items-center gap-x-5 gap-y-2 px-4 py-3 text-sm sm:px-6">
                        <Wordmark href="/agreements" />
                        <Link href="/agreements" className="text-stone-600 hover:text-stone-900">
                            Agreements
                        </Link>
                        <Link href="/teams" className="text-stone-600 hover:text-stone-900">
                            Teams
                        </Link>
                        {viewer.is_admin && (
                            <Link href="/admin/users" className="text-stone-600 hover:text-stone-900">
                                Admin
                            </Link>
                        )}
                        <div className="ml-auto flex items-center gap-4">
                            {teams.length > 1 && current_team && (
                                <select
                                    aria-label="Current team"
                                    value={current_team.id}
                                    onChange={(event) => router.put(`/teams/${event.target.value}/current`)}
                                    className="rounded-md border border-stone-300 bg-white px-2 py-1"
                                >
                                    {teams.map((team) => (
                                        <option key={team.id} value={team.id}>
                                            {team.name}
                                        </option>
                                    ))}
                                </select>
                            )}
                            <InboxBell unread={inbox_unread} />
                            <Link href="/profile" className="text-stone-600 hover:text-stone-900">
                                {viewer.name}
                            </Link>
                            <Link
                                href="/logout"
                                method="post"
                                as="button"
                                className="text-stone-600 hover:text-stone-900"
                            >
                                Sign out
                            </Link>
                        </div>
                    </div>
                </nav>
            )}
            <div className="mx-auto max-w-6xl px-4 py-8 sm:px-6">
                <StatusBanner message={warning} tone="warning" />
                <StatusBanner message={status} />
                <header className="mb-8 flex flex-wrap items-start justify-between gap-6 border-b border-stone-200 pb-6">
                    <div className="min-w-0">
                        {eyebrow && <p className="text-sm text-stone-500">{eyebrow}</p>}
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
        <Link href="/inbox" aria-label={label} title={label} className="relative text-stone-600 hover:text-stone-900">
            <svg aria-hidden viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className="size-5">
                <path d="M10 3a4.5 4.5 0 0 0-4.5 4.5v2.4c0 .8-.3 1.6-.8 2.2L4 13h12l-.7-.9a3.5 3.5 0 0 1-.8-2.2V7.5A4.5 4.5 0 0 0 10 3Z" />
                <path d="M8.2 15.5a1.9 1.9 0 0 0 3.6 0" strokeLinecap="round" />
            </svg>
            {unread > 0 && (
                <span className="absolute -top-1.5 -right-2 min-w-4 rounded-full bg-indigo-600 px-1 text-center text-[10px] leading-4 font-semibold text-white tabular-nums">
                    {unread > 9 ? '9+' : unread}
                </span>
            )}
        </Link>
    );
}
