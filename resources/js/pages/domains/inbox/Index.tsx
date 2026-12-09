import { Link, router } from '@inertiajs/react';

import { Button, Card, CheckCopyLink, Page, SegmentedControl } from '../../../ui';

interface Item {
    id: string;
    tone: 'info' | 'success' | 'warning';
    title: string;
    body: string | null;
    link: string | null;
    read: boolean;
    archived: boolean;
    created_at: string;
}

const dots = { info: 'bg-indigo-500', success: 'bg-emerald-500', warning: 'bg-amber-500' };

type View = 'inbox' | 'archived';

const act = (method: 'post' | 'delete', url: string) =>
    method === 'post' ? router.post(url, {}, { preserveScroll: true }) : router.delete(url, { preserveScroll: true });

/**
 * (ai) Notes from the app (an invitation, and later finished reviews), newest first. Opening one marks it read; each
 * can be marked unread again to come back to, or archived out of the way (and restored from Archived).
 */
export default function Index({ items, view }: { items: Item[]; view: View }) {
    const unread = items.filter((item) => !item.read).length;
    const actionClass =
        'rounded px-2 py-1 text-xs font-medium text-stone-500 hover:bg-stone-100 hover:text-stone-900 focus:opacity-100';

    return (
        <Page
            title="Inbox"
            aside={
                view === 'inbox' &&
                unread > 0 && (
                    <Button variant="secondary" onClick={() => router.put('/inbox', {}, { preserveScroll: true })}>
                        Mark all read
                    </Button>
                )
            }
        >
            <div className="mb-4">
                <SegmentedControl<View>
                    label="Show"
                    options={[
                        { value: 'inbox', label: 'Inbox' },
                        { value: 'archived', label: 'Archived' },
                    ]}
                    value={view}
                    onChange={(next) => router.get('/inbox', next === 'archived' ? { view: 'archived' } : {})}
                />
            </div>
            {items.length === 0 ? (
                <p className="text-sm text-stone-600">
                    {view === 'archived'
                        ? 'Nothing archived.'
                        : 'Nothing new. Requests to sign or review, and news about your agreements, show up here; finished to-dos move to Archived.'}
                </p>
            ) : (
                <Card>
                    <ul className="divide-y divide-stone-200">
                        {items.map((item) => (
                            <li key={item.id} className="group flex items-start gap-2">
                                <Link
                                    href={`/inbox/${item.id}`}
                                    method="put"
                                    as="button"
                                    className="flex min-w-0 flex-1 items-start gap-3 px-1 py-3 text-left hover:bg-stone-50"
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
                                <span className="flex shrink-0 gap-1 py-2.5 sm:opacity-0 sm:group-focus-within:opacity-100 sm:group-hover:opacity-100">
                                    {view === 'archived' ? (
                                        <button
                                            type="button"
                                            className={actionClass}
                                            onClick={() => act('delete', `/inbox/${item.id}/archive`)}
                                        >
                                            Move to inbox
                                        </button>
                                    ) : (
                                        <>
                                            {item.read && (
                                                <button
                                                    type="button"
                                                    className={actionClass}
                                                    onClick={() => act('delete', `/inbox/${item.id}/read`)}
                                                >
                                                    Mark unread
                                                </button>
                                            )}
                                            <button
                                                type="button"
                                                className={actionClass}
                                                onClick={() => act('post', `/inbox/${item.id}/archive`)}
                                            >
                                                Archive
                                            </button>
                                        </>
                                    )}
                                </span>
                            </li>
                        ))}
                    </ul>
                </Card>
            )}
            <div className="mt-6">
                <CheckCopyLink />
            </div>
        </Page>
    );
}
