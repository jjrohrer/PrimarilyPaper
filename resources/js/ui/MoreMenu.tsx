import React, { type ReactNode, useEffect, useLayoutEffect, useRef, useState } from 'react';

/**
 * (ai) The less-used actions of a row, folded behind "More ▾", so a row shows only what a newcomer needs. Each item is
 * a link or a button; the menu closes on a choice, a click elsewhere, or Escape. `kebab` draws the button as three dots,
 * for a row that already has buttons; its label is then for screen readers and the tooltip.
 */
export function MoreMenu({
    label = 'More',
    kebab = false,
    children,
}: {
    label?: string;
    kebab?: boolean;
    children: ReactNode;
}) {
    const [open, setOpen] = useState(false);
    // (ai) Placed against the window, not its row: a table that scrolls sideways clips anything inside it (A11Y-33).
    // Once drawn, it's measured and kept 8px inside the window: right-aligned to the button when that fits, else
    // shifted; below the button, else above, else on the roomier side with its own scrollbar (400% zoom).
    const [place, setPlace] = useState<{ top: number; left: number; maxHeight?: number } | null>(null);
    const measure = () => {
        const at = button.current?.getBoundingClientRect();
        if (!at) return;
        setPlace({ top: at.bottom + 4, left: Math.max(8, at.left) });
    };
    useLayoutEffect(() => {
        const at = button.current?.getBoundingClientRect();
        if (!open || !at || !menu.current) return;
        const gap = 8;
        const width = menu.current.offsetWidth;
        const height = menu.current.scrollHeight;
        const left = Math.min(Math.max(gap, at.right - width), Math.max(gap, window.innerWidth - width - gap));
        const below = window.innerHeight - at.bottom - 4 - gap;
        const above = at.top - 4 - gap;
        const next =
            height <= below
                ? { top: at.bottom + 4, left }
                : height <= above
                  ? { top: at.top - 4 - height, left }
                  : below >= above
                    ? { top: at.bottom + 4, left, maxHeight: Math.max(below, 48) }
                    : { top: Math.max(gap, at.top - 4 - above), left, maxHeight: Math.max(above, 48) };
        if (place && next.top === place.top && next.left === place.left && next.maxHeight === place.maxHeight) return;
        setPlace(next);
    }, [open, place]);
    const box = useRef<HTMLSpanElement>(null);
    const menu = useRef<HTMLSpanElement>(null);
    const button = useRef<HTMLButtonElement>(null);
    const items = () => Array.from(menu.current?.querySelectorAll<HTMLElement>('a, button') ?? []);
    // (ai) A menu, as screen readers announce it: items are menuitems, focus moves into it on opening, and the arrow
    // keys, Home and End move between them.
    useEffect(() => {
        if (!open) return;
        const all = items();
        all.forEach((item) => {
            item.setAttribute('role', 'menuitem');
            item.setAttribute('tabindex', '-1');
        });
        all[0]?.focus();
    }, [open]);
    const move = (event: React.KeyboardEvent) => {
        const all = items();
        const at = all.indexOf(document.activeElement as HTMLElement);
        const go = (index: number) => all[(index + all.length) % all.length]?.focus();
        if (event.key === 'ArrowDown') go(at + 1);
        else if (event.key === 'ArrowUp') go(at - 1);
        else if (event.key === 'Home') go(0);
        else if (event.key === 'End') go(all.length - 1);
        else if (event.key === 'Tab') {
            // (ai) Leave the menu as if it weren't there: focus back on the button, and Tab moves on from it.
            setOpen(false);
            button.current?.focus();
            return;
        } else return;
        event.preventDefault();
    };
    useEffect(() => {
        if (!open) return;
        const away = (event: MouseEvent) => {
            if (!box.current?.contains(event.target as Node)) setOpen(false);
        };
        const escape = (event: KeyboardEvent) => {
            if (event.key !== 'Escape') return;
            setOpen(false);
            button.current?.focus();
        };
        const close = () => setOpen(false);
        // (ai) Scrolling the page moves the button away from the menu, so it closes; scrolling the menu itself doesn't.
        const scrolled = (event: Event) => {
            if (!menu.current?.contains(event.target as Node)) setOpen(false);
        };
        document.addEventListener('mousedown', away);
        document.addEventListener('keydown', escape);
        window.addEventListener('resize', close);
        window.addEventListener('scroll', scrolled, true);
        return () => {
            document.removeEventListener('mousedown', away);
            document.removeEventListener('keydown', escape);
            window.removeEventListener('resize', close);
            window.removeEventListener('scroll', scrolled, true);
        };
    }, [open]);
    return (
        <span ref={box} className="relative inline-block text-left">
            <button
                ref={button}
                type="button"
                aria-haspopup="menu"
                aria-expanded={open}
                onClick={() => {
                    if (!open) measure();
                    setOpen(!open);
                }}
                onKeyDown={(event) => {
                    if (event.key === 'ArrowDown') {
                        event.preventDefault();
                        measure();
                        setOpen(true);
                    }
                }}
                aria-label={kebab ? label : undefined}
                title={kebab ? label : undefined}
                className={
                    kebab
                        ? 'inline-flex size-9 cursor-pointer items-center justify-center rounded-md text-ink-2 hover:bg-surface-muted hover:text-ink'
                        : 'cursor-pointer text-ink-3 underline hover:text-ink'
                }
            >
                {kebab ? (
                    <svg aria-hidden viewBox="0 0 20 20" fill="currentColor" className="size-5">
                        <circle cx="10" cy="4.5" r="1.5" />
                        <circle cx="10" cy="10" r="1.5" />
                        <circle cx="10" cy="15.5" r="1.5" />
                    </svg>
                ) : (
                    <>
                        {label} <span aria-hidden>▾</span>
                    </>
                )}
            </button>
            {open && place && (
                <span
                    ref={menu}
                    role="menu"
                    onKeyDown={move}
                    onClick={() => setOpen(false)}
                    style={place}
                    className="fixed z-40 flex max-h-[calc(100dvh-1rem)] max-w-[calc(100vw-1rem)] overflow-y-auto min-w-40 flex-col rounded-md bg-surface py-1 text-left shadow-pop ring-1 ring-line-soft [&>*]:px-3 [&>*]:py-1.5 [&>*]:text-left [&>*:hover]:bg-surface-muted"
                >
                    {children}
                </span>
            )}
        </span>
    );
}
