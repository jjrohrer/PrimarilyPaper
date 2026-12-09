import { Link, usePage } from '@inertiajs/react';

import type { SharedProps } from './types';

/** (ai) The product name as a link home. Large on signed-out screens, small in the app bar. */
export function Wordmark({ href = '/', size = 'small' }: { href?: string; size?: 'small' | 'large' }) {
    const { name } = usePage<SharedProps>().props;

    return (
        <Link
            href={href}
            className={`font-semibold tracking-tight text-ink ${size === 'large' ? 'text-3xl' : 'text-sm'}`}
        >
            <span aria-hidden className="mr-1.5 inline-block size-2.5 rounded-sm bg-action align-middle" />
            {name}
        </Link>
    );
}
