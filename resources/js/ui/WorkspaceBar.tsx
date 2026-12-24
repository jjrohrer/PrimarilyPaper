import { Link } from '@inertiajs/react';

import type { EngagementRef } from './types';

/**
 * (ai) Under the navigation on every page while working in an engagement: which one it is, and the way out. On an
 * agreement in no engagement it says so.
 */
export function WorkspaceBar({ engagement, wide = false }: { engagement: EngagementRef | null; wide?: boolean }) {
    return (
        <div
            className={`border-b text-sm ${engagement ? 'border-accent-line bg-accent-soft' : 'border-line-soft bg-surface-muted'}`}
        >
            <nav
                aria-label="Engagement"
                className={`mx-auto flex items-center justify-between gap-4 px-4 py-2 sm:px-6 ${wide ? '' : 'max-w-6xl'}`}
            >
                {engagement ? (
                    <Link
                        href={`/engagements/${engagement.id}`}
                        className="flex min-w-0 items-center gap-2 text-accent-strong hover:underline"
                    >
                        <svg
                            aria-hidden
                            viewBox="0 0 20 20"
                            fill="none"
                            stroke="currentColor"
                            strokeWidth="1.6"
                            className="size-4 shrink-0"
                        >
                            <path
                                d="M2.5 15.5v-11h5l1.7 2h8.3v9a.5.5 0 0 1-.5.5H3a.5.5 0 0 1-.5-.5Z"
                                strokeLinejoin="round"
                            />
                        </svg>
                        <span className="shrink-0">Engagement</span>
                        <span className="truncate font-semibold">{engagement.name}</span>
                    </Link>
                ) : (
                    <span className="text-ink-2">Not in an engagement</span>
                )}
                <Link href="/agreements" className="shrink-0 text-ink-2 underline">
                    All agreements
                </Link>
            </nav>
        </div>
    );
}
