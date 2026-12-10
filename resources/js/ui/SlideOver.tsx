import { useEffect, useId, useRef, type ReactNode } from 'react';

/**
 * (ai) A temporary look at something without leaving the page (a template preview, a document): a panel that slides
 * in from the right over three-quarters of the screen (all of it on a phone), on a dimmed backdrop. It is plainly a
 * detour: ✕ at the top, Close at the bottom, Escape or a click on the backdrop all go back. Built on <dialog>, so
 * focus stays inside while it's open. Pair it with `flash()` on close to show where the person was.
 */
export function SlideOver({
    open,
    onClose,
    eyebrow,
    title,
    actions,
    children,
}: {
    open: boolean;
    onClose: () => void;
    eyebrow?: string;
    title: string;
    /** (ai) Buttons beside Close in the footer, e.g. "Use this template". */
    actions?: ReactNode;
    children: ReactNode;
}) {
    const dialog = useRef<HTMLDialogElement>(null);
    const titleId = useId();
    useEffect(() => {
        const element = dialog.current;
        if (!element) return;
        if (open && !element.open) {
            element.showModal();
            // (ai) Focus the title, not the body: a screen reader would otherwise read the whole document at once
            // (A11Y-30). The body is a tab stop of its own so the keyboard can scroll it.
            element.querySelector<HTMLElement>('[data-slideover-title]')?.focus();
        }
        if (!open && element.open) element.close();
    }, [open]);

    return (
        <dialog
            ref={dialog}
            onClose={onClose}
            onClick={(event) => {
                if (event.target === dialog.current) onClose();
            }}
            aria-labelledby={titleId}
            className="slide-over m-0 ml-auto h-dvh max-h-none w-full max-w-none border-l border-line bg-surface p-0 text-ink shadow-modal backdrop:bg-ink/40 md:w-3/4"
        >
            {open && (
                <div className="flex h-full flex-col">
                    <header className="flex items-start justify-between gap-4 border-b border-line-soft bg-surface-muted px-5 py-4">
                        <div className="min-w-0">
                            {eyebrow && (
                                <p className="text-xs font-semibold tracking-wide text-ink-3 uppercase">{eyebrow}</p>
                            )}
                            <h2
                                id={titleId}
                                data-slideover-title
                                tabIndex={-1}
                                className="text-lg font-semibold break-words outline-none"
                            >
                                {title}
                            </h2>
                        </div>
                        <button
                            type="button"
                            aria-label="Close"
                            title="Close (Esc)"
                            onClick={onClose}
                            className="cursor-pointer rounded-md p-1.5 text-ink-3 hover:bg-line-soft hover:text-ink"
                        >
                            <svg
                                aria-hidden="true"
                                className="h-6 w-6"
                                fill="none"
                                stroke="currentColor"
                                viewBox="0 0 24 24"
                            >
                                <path
                                    strokeLinecap="round"
                                    strokeLinejoin="round"
                                    strokeWidth={2}
                                    d="M6 18L18 6M6 6l12 12"
                                />
                            </svg>
                        </button>
                    </header>
                    <div
                        data-slideover-body
                        tabIndex={0}
                        role="region"
                        aria-labelledby={titleId}
                        className="flex-1 overflow-y-auto px-5 py-5 outline-none focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-accent"
                    >
                        {children}
                    </div>
                    <footer className="flex items-center justify-between gap-3 border-t border-line-soft bg-surface-muted px-5 py-3">
                        <p className="hidden text-xs text-ink-3 sm:block">Press Esc to go back.</p>
                        <div className="ml-auto flex gap-2">
                            <button
                                type="button"
                                onClick={onClose}
                                className="cursor-pointer rounded-md border border-line bg-surface px-3 py-2 text-sm font-medium text-ink-2 hover:bg-surface-muted"
                            >
                                Close
                            </button>
                            {actions}
                        </div>
                    </footer>
                </div>
            )}
        </dialog>
    );
}

/** (ai) Pulses an element (by id) so the eye lands back where the person was, e.g. after closing a SlideOver. */
export function flash(id: string) {
    const element = document.getElementById(id);
    if (!element) return;
    element.scrollIntoView({ block: 'nearest' });
    const calm = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ?? false;
    element.animate?.(
        [
            { boxShadow: '0 0 0 4px rgb(252 211 77)', backgroundColor: 'rgb(254 243 199)' },
            { boxShadow: '0 0 0 4px transparent', backgroundColor: 'transparent' },
        ],
        { duration: calm ? 500 : 1600, easing: 'ease-out' },
    );
}
