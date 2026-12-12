import { Link, usePage } from '@inertiajs/react';

import type { SharedProps } from './types';

/** (ai) The mark and the product name as a link home. Large on signed-out screens, small in the app bar. */
export function Wordmark({ href = '/', size = 'small' }: { href?: string; size?: 'small' | 'large' }) {
    const { name } = usePage<SharedProps>().props;

    return (
        <Link
            href={href}
            className={`inline-flex items-center font-semibold tracking-tight text-ink ${size === 'large' ? 'gap-1 text-3xl' : 'gap-0.5 text-sm'}`}
        >
            <img src="/mark.svg" alt="" className={size === 'large' ? 'size-10' : 'size-6'} />
            {name}
        </Link>
    );
}
