import React, { type ReactNode, useEffect, useRef, useState } from 'react';

/**
 * (ai) The less-used actions of a row, folded behind "More ▾", so a row shows only what a newcomer needs. Each item is
 * a link or a button; the menu closes on a choice, a click elsewhere, or Escape.
 */
export function MoreMenu({ label = 'More', children }: { label?: string; children: ReactNode }) {
    const [open, setOpen] = useState(false);
    // (ai) Placed against the window, not its row: a table that scrolls sideways clips anything inside it (A11Y-33).
    // It opens downwards, or upwards when there isn't room below, and right-aligned to the button.
    const [place, setPlace] = useState<{ top?: number; bottom?: number; right: number } | null>(null);
    const measure = () => {
        const at = button.current?.getBoundingClientRect();
        if (!at) return;
        const right = window.innerWidth - at.right;
        const below = window.innerHeight - at.bottom;
        setPlace(
            below < 200 && at.top > below
                ? { bottom: window.innerHeight - at.top + 4, right }
                : { top: at.bottom + 4, right },
        );
    };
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
        document.addEventListener('mousedown', away);
        document.addEventListener('keydown', escape);
        window.addEventListener('resize', close);
        window.addEventListener('scroll', close, true);
        return () => {
            document.removeEventListener('mousedown', away);
            document.removeEventListener('keydown', escape);
            window.removeEventListener('resize', close);
            window.removeEventListener('scroll', close, true);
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
                className="cursor-pointer text-ink-3 underline hover:text-ink"
            >
                {label} <span aria-hidden>▾</span>
            </button>
            {open && place && (
                <span
                    ref={menu}
                    role="menu"
                    onKeyDown={move}
                    onClick={() => setOpen(false)}
                    style={place}
                    className="fixed z-40 flex max-h-[calc(100dvh-1rem)] overflow-y-auto min-w-40 flex-col rounded-md bg-surface py-1 text-left shadow-pop ring-1 ring-line-soft [&>*]:px-3 [&>*]:py-1.5 [&>*]:text-left [&>*:hover]:bg-surface-muted"
                >
                    {children}
                </span>
            )}
        </span>
    );
}
