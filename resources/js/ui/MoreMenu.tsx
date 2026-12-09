import { type ReactNode, useEffect, useRef, useState } from 'react';

/**
 * (ai) The less-used actions of a row, folded behind "More ▾", so a row shows only what a newcomer needs. Each item is
 * a link or a button; the menu closes on a choice, a click elsewhere, or Escape.
 */
export function MoreMenu({ label = 'More', children }: { label?: string; children: ReactNode }) {
    const [open, setOpen] = useState(false);
    const box = useRef<HTMLSpanElement>(null);
    useEffect(() => {
        if (!open) return;
        const away = (event: MouseEvent) => {
            if (!box.current?.contains(event.target as Node)) setOpen(false);
        };
        const escape = (event: KeyboardEvent) => event.key === 'Escape' && setOpen(false);
        document.addEventListener('mousedown', away);
        document.addEventListener('keydown', escape);
        return () => {
            document.removeEventListener('mousedown', away);
            document.removeEventListener('keydown', escape);
        };
    }, [open]);
    return (
        <span ref={box} className="relative inline-block text-left">
            <button
                type="button"
                aria-haspopup="menu"
                aria-expanded={open}
                onClick={() => setOpen(!open)}
                className="cursor-pointer text-stone-500 underline hover:text-stone-900"
            >
                {label} ▾
            </button>
            {open && (
                <span
                    role="menu"
                    onClick={() => setOpen(false)}
                    className="absolute right-0 z-20 mt-1 flex min-w-40 flex-col rounded-md bg-white py-1 text-left shadow-lg ring-1 ring-stone-200 [&>*]:px-3 [&>*]:py-1.5 [&>*]:text-left [&>*:hover]:bg-stone-100"
                >
                    {children}
                </span>
            )}
        </span>
    );
}
