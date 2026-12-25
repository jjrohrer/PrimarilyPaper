import { Link } from '@inertiajs/react';

/**
 * (ai) Across the top of every page while an admin is using the app as someone else: whose account it is, and the way
 * back to their own. It stays in view as the page scrolls. The app adds it around every page (app.tsx).
 */
export function ImpersonationBanner({ name, email }: { name: string; email: string }) {
    return (
        <aside
            aria-label="Impersonation"
            className="sticky top-0 z-30 border-b border-warning-line bg-warning-soft text-sm text-warning-ink print:hidden"
        >
            <div className="mx-auto flex max-w-6xl items-center justify-between gap-4 px-4 py-2 sm:px-6">
                <p className="min-w-0 break-words">
                    Impersonating <span className="font-semibold">{name}</span> ({email})
                </p>
                <Link href="/logout" method="post" as="button" className="shrink-0 font-medium underline">
                    Sign out
                </Link>
            </div>
        </aside>
    );
}
