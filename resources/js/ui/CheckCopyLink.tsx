import { Link } from '@inertiajs/react';

/**
 * (ai) Points to the public checker at /verify, which anyone can use without an account. One wording everywhere it
 * appears (home page, Agreements, Inbox), so it can't drift.
 */
export function CheckCopyLink() {
    return (
        <p className="text-sm text-stone-600">
            Got a copy of an agreement, from us or anyone else?{' '}
            <Link href="/verify" className="font-medium text-stone-900 underline">
                Check that it&apos;s genuine
            </Link>
            .
        </p>
    );
}
