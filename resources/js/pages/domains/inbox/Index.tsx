import { Link, router } from '@inertiajs/react';

import { Button, Card, Page } from '../../../ui';

interface Item {
    id: string;
    tone: 'info' | 'success' | 'warning';
    title: string;
    body: string | null;
    link: string | null;
    read: boolean;
    created_at: string;
}

const dots = { info: 'bg-indigo-500', success: 'bg-emerald-500', warning: 'bg-amber-500' };

/** (ai) Notes from the app (an invitation, and later finished reviews), newest first. Opening one marks it read. */
export default function Index({ items }: { items: Item[] }) {
    const unread = items.filter((item) => !item.read).length;

    return (
        <Page
            title="Inbox"
            aside={
                unread > 0 && (
                    <Button variant="secondary" onClick={() => router.put('/inbox', {}, { preserveScroll: true })}>
                        Mark all read
                    </Button>
                )
            }
        >
            {items.length === 0 ? (
                <p className="text-sm text-stone-600">
                    Nothing here yet. Invitations and other news will show up here.
                </p>
            ) : (
                <Card>
                    <ul className="divide-y divide-stone-200">
                        {items.map((item) => (
                            <li key={item.id}>
                                <Link
                                    href={`/inbox/${item.id}`}
                                    method="put"
                                    as="button"
                                    className="flex w-full items-start gap-3 px-1 py-3 text-left hover:bg-stone-50"
                                >
                                    <span
                                        aria-hidden
                                        className={`mt-1.5 size-2 shrink-0 rounded-full ${item.read ? 'bg-transparent' : dots[item.tone]}`}
                                    />
                                    <span className="min-w-0 flex-1">
                                        <span
                                            className={`block text-sm ${item.read ? 'text-stone-700' : 'font-semibold text-stone-900'}`}
                                        >
                                            {item.title}
                                            {!item.read && <span className="sr-only"> (unread)</span>}
                                        </span>
                                        {item.body && <span className="block text-sm text-stone-600">{item.body}</span>}
                                    </span>
                                    <time className="shrink-0 text-xs text-stone-500" dateTime={item.created_at}>
                                        {new Date(item.created_at).toLocaleString([], {
                                            dateStyle: 'medium',
                                            timeStyle: 'short',
                                        })}
                                    </time>
                                </Link>
                            </li>
                        ))}
                    </ul>
                </Card>
            )}
        </Page>
    );
}
