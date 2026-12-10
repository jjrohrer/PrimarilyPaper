import { router } from '@inertiajs/react';

import { Button, Card, CheckCopyLink, Page, SegmentedControl, ToolButton } from '../../../ui';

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

const dots = { info: 'bg-accent', success: 'bg-success-ink', warning: 'bg-warning-ink' };

type View = 'inbox' | 'archived';

const act = (method: 'post' | 'delete', url: string) =>
    method === 'post' ? router.post(url, {}, { preserveScroll: true }) : router.delete(url, { preserveScroll: true });

/**
 * (ai) Archive and Move to inbox take the item off this list, so focus goes to the next item (or the previous one when
 * it was last, or the page when the list empties) instead of falling to the page body; the confirmation is the flash
 * status the Toast announces (A11Y-29).
 */
const moveOut = (items: Item[], item: Item, method: 'post' | 'delete') => {
    const at = items.indexOf(item);
    const neighbour = items[at + 1] ?? items[at - 1];
    const url = `/inbox/${item.id}/archive`;
    const options = {
        preserveScroll: true,
        onSuccess: () =>
            window.requestAnimationFrame(() =>
                (
                    (neighbour && document.getElementById(`inbox-link-${neighbour.id}`)) ||
                    document.getElementById('main')
                )?.focus(),
            ),
    };
    if (method === 'post') router.post(url, {}, options);
    else router.delete(url, options);
};

/**
 * (ai) Notes from the app (an invitation, and later finished reviews), newest first. Opening one marks it read; each
 * can be marked unread again to come back to, or archived out of the way (and restored from Archived).
 */
export default function Index({ items, view }: { items: Item[]; view: View }) {
    const unread = items.filter((item) => !item.read).length;
    const actionClass = 'px-2 py-1 font-medium hover:bg-surface-muted focus:opacity-100';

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
                <p className="text-sm text-ink-2">
                    {view === 'archived'
                        ? 'Nothing archived.'
                        : 'Nothing new. Requests to sign or review, and news about your agreements, show up here; finished to-dos move to Archived.'}
                </p>
            ) : (
                <Card>
                    <ul className="divide-y divide-line-soft">
                        {items.map((item) => (
                            <li key={item.id} className="group flex flex-col sm:flex-row sm:items-start sm:gap-2">
                                {/* (ai) A real link to where the note points (A11Y-18): a plain click marks it read on the
                                    way (PUT /inbox/{id} redirects there); opening it in a new tab just goes. */}
                                <a
                                    id={`inbox-link-${item.id}`}
                                    href={item.link ?? `/inbox`}
                                    onClick={(event) => {
                                        if (event.metaKey || event.ctrlKey || event.shiftKey || event.button !== 0)
                                            return;
                                        event.preventDefault();
                                        router.put(`/inbox/${item.id}`);
                                    }}
                                    aria-labelledby={`inbox-title-${item.id}`}
                                    aria-describedby={item.body ? `inbox-body-${item.id}` : undefined}
                                    className="flex min-w-0 flex-1 flex-wrap items-start gap-x-3 gap-y-1 px-1 py-3 text-left hover:bg-surface-muted sm:flex-nowrap"
                                >
                                    <span
                                        aria-hidden
                                        className={`mt-1.5 size-2 shrink-0 rounded-full ${item.read ? 'bg-transparent' : dots[item.tone]}`}
                                    />
                                    <span className="min-w-0 flex-1">
                                        <span
                                            id={`inbox-title-${item.id}`}
                                            className={`block text-sm ${item.read ? 'text-ink-2' : 'font-semibold text-ink'}`}
                                        >
                                            {item.title}
                                            {!item.read && <span className="sr-only"> (unread)</span>}
                                        </span>
                                        {item.body && (
                                            <span id={`inbox-body-${item.id}`} className="block text-sm text-ink-2">
                                                {item.body}
                                            </span>
                                        )}
                                    </span>
                                    {/* (ai) On a phone the date goes under the title, so the title keeps the row's width (A11Y-32). */}
                                    <time
                                        className="w-full shrink-0 pl-5 text-xs text-ink-3 sm:w-auto sm:pl-0"
                                        dateTime={item.created_at}
                                    >
                                        {new Date(item.created_at).toLocaleString([], {
                                            dateStyle: 'medium',
                                            timeStyle: 'short',
                                        })}
                                    </time>
                                </a>
                                <span className="flex shrink-0 flex-wrap gap-1 pb-2 pl-4 sm:py-2.5 sm:pl-0 sm:opacity-0 sm:group-focus-within:opacity-100 sm:group-hover:opacity-100">
                                    {view === 'archived' ? (
                                        <ToolButton
                                            className={actionClass}
                                            onClick={() => moveOut(items, item, 'delete')}
                                            aria-label={`Move to inbox: ${item.title}`}
                                        >
                                            Move to inbox
                                        </ToolButton>
                                    ) : (
                                        <>
                                            {item.read && (
                                                <ToolButton
                                                    className={actionClass}
                                                    onClick={() => act('delete', `/inbox/${item.id}/read`)}
                                                    aria-label={`Mark unread: ${item.title}`}
                                                >
                                                    Mark unread
                                                </ToolButton>
                                            )}
                                            <ToolButton
                                                className={actionClass}
                                                onClick={() => moveOut(items, item, 'post')}
                                                aria-label={`Archive: ${item.title}`}
                                            >
                                                Archive
                                            </ToolButton>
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
