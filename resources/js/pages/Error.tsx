import { Link, usePage } from '@inertiajs/react';

import { Page } from '../ui';
import type { SharedProps } from '../ui/types';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

/**
 * (ai) Error pages sit in the normal page frame, with a heading, a sentence saying what happened and a way back, not a
 * bare "404 Not Found" (A11Y-39). A missing agreement and one the viewer can't open both read as not found.
 */
export default function Error({ error }: Props) {
    const { viewer } = usePage<SharedProps>().props;
    const { title, explain } =
        error.status === 404
            ? { title: 'Page not found', explain: 'This page doesn’t exist, or you don’t have access to it.' }
            : error.status === 403
              ? { title: 'Not allowed', explain: 'Your account doesn’t have permission to open this page.' }
              : error.status === 419
                ? { title: 'Page expired', explain: 'This page had expired. Go back and try again.' }
                : error.status >= 500
                  ? { title: 'Something went wrong', explain: 'The server couldn’t complete this request. Try again.' }
                  : { title: error.message, explain: 'This request couldn’t be completed.' };

    return (
        <Page eyebrow={`Error ${error.status}`} title={title}>
            <p className="mb-4 max-w-2xl text-sm text-ink-2">{explain}</p>
            <p className="text-sm">
                {viewer ? (
                    <Link href="/agreements" className="underline">
                        Go to Agreements
                    </Link>
                ) : (
                    <Link href="/" className="underline">
                        Go to the home page
                    </Link>
                )}
            </p>
        </Page>
    );
}
