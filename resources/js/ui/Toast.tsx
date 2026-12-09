import { usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import type { SharedProps } from './types';

const tones = {
    success: 'bg-emerald-50 text-emerald-900 ring-emerald-300',
    warning: 'bg-amber-50 text-amber-900 ring-amber-300',
};

/**
 * (ai) The note after an action ("Archived.", "Too many attempts…"), floating at the bottom right (at the top it covered page actions) so it never pushes
 * the page down or moves the scroll. It closes with ✕ and fades on its own: confirmations after 4 seconds,
 * warnings after 8 (hovering keeps it open).
 */
export function Toast() {
    const page = usePage<SharedProps>();
    const { status, warning } = page.props;
    const [note, setNote] = useState<{ text: string; tone: keyof typeof tones } | null>(null);
    const [hovered, setHovered] = useState(false);

    useEffect(() => {
        // (ai) A flash message lasts one response, so each new page object with one is a new note.
        if (warning) setNote({ text: warning, tone: 'warning' });
        else if (status) setNote({ text: status, tone: 'success' });
    }, [page]); // eslint-disable-line react-hooks/exhaustive-deps

    useEffect(() => {
        if (!note || hovered) return;
        const timer = window.setTimeout(() => setNote(null), note.tone === 'warning' ? 8000 : 4000);
        return () => window.clearTimeout(timer);
    }, [note, hovered]);

    if (!note) return null;

    return (
        <div className="pointer-events-none fixed inset-x-4 bottom-6 z-50 flex justify-end sm:inset-x-auto sm:right-6">
            <div
                role={note.tone === 'warning' ? 'alert' : 'status'}
                onMouseEnter={() => setHovered(true)}
                onMouseLeave={() => setHovered(false)}
                className={`toast pointer-events-auto flex max-w-sm items-start gap-3 rounded-md px-4 py-3 text-sm shadow-lg ring-1 ${tones[note.tone]}`}
            >
                <p className="flex-1">{note.text}</p>
                <button
                    type="button"
                    aria-label="Dismiss"
                    onClick={() => setNote(null)}
                    className="-mt-0.5 -mr-1 rounded px-1 opacity-60 hover:opacity-100"
                >
                    ✕
                </button>
            </div>
        </div>
    );
}
