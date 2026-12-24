import { usePage } from '@inertiajs/react';
import { useEffect, useLayoutEffect, useState } from 'react';

import type { SharedProps } from './types';

const tones = {
    success: 'bg-success-soft text-success-ink ring-success-line',
    warning: 'bg-warning-soft text-warning-ink ring-warning-line',
};

type Tone = keyof typeof tones;

/**
 * (ai) The note after an action ("Archived.", "Too many attempts…"), floating at the top right just under the app
 * bar, where people expect notices (JJ, 2026-12-12), so it never pushes the page down or moves the scroll. While the
 * page's own buttons are there, it sits just below them instead of covering them.
 * Confirmations fade after 6 seconds unless hovered or focused; warnings stay until dismissed with ✕, since they say
 * what to do next (A11Y-12). Screen readers hear it through live regions that are always on the page, because some
 * (VoiceOver) ignore a live region that appears with its text already in it.
 */
export function Toast({ sample }: { sample?: { text: string; tone: Tone } }) {
    if (sample) return <Note text={sample.text} tone={sample.tone} onClose={() => {}} />;
    return <LiveToast />;
}

function LiveToast() {
    const page = usePage<SharedProps>();
    const { status, warning } = page.props;
    const [note, setNote] = useState<{ text: string; tone: Tone } | null>(null);
    const [held, setHeld] = useState(false);

    useEffect(() => {
        // (ai) A flash message lasts one response, so each new page object with one is a new note.
        if (warning) setNote({ text: warning, tone: 'warning' });
        else if (status) setNote({ text: status, tone: 'success' });
    }, [page]); // eslint-disable-line react-hooks/exhaustive-deps

    // (ai) What the live regions say. Emptied first and written a moment later, so the same words twice in a row
    // ("Archived." after "Archived.") still change the region and are spoken again; emptied when the note goes (A11Y-29).
    const [spoken, setSpoken] = useState<{ text: string; tone: Tone } | null>(null);
    useEffect(() => {
        setSpoken(null);
        if (!note) return;
        const timer = window.setTimeout(() => setSpoken(note), 100);
        return () => window.clearTimeout(timer);
    }, [note]);

    useEffect(() => {
        if (!note || held || note.tone === 'warning') return;
        const timer = window.setTimeout(() => setNote(null), 6000);
        return () => window.clearTimeout(timer);
    }, [note, held]);

    const top = useTopBelowActions(note !== null);

    return (
        <>
            <div role="status" aria-live="polite" className="sr-only">
                {spoken?.tone === 'success' ? spoken.text : ''}
            </div>
            <div role="alert" aria-live="assertive" className="sr-only">
                {spoken?.tone === 'warning' ? spoken.text : ''}
            </div>
            {note && (
                <div
                    style={{ top }}
                    className="pointer-events-none fixed inset-x-4 z-50 flex justify-end sm:inset-x-auto sm:right-6"
                >
                    <Note text={note.text} tone={note.tone} onClose={() => setNote(null)} onHold={setHeld} />
                </div>
            )}
        </>
    );
}

const UNDER_APP_BAR = 64;

/** (ai) Where the note's top edge goes: under the app bar, or under the page header's buttons while they're in view. */
function useTopBelowActions(showing: boolean): number {
    const [top, setTop] = useState(UNDER_APP_BAR);
    useLayoutEffect(() => {
        if (!showing) return;
        const place = () => {
            const box = document.querySelector('[data-page-aside]')?.getBoundingClientRect();
            const covered = box && box.height > 0 && box.bottom > UNDER_APP_BAR && box.top < window.innerHeight / 2;
            setTop(covered ? Math.round(box.bottom) + 8 : UNDER_APP_BAR);
        };
        place();
        window.addEventListener('scroll', place, { passive: true });
        window.addEventListener('resize', place);
        return () => {
            window.removeEventListener('scroll', place);
            window.removeEventListener('resize', place);
        };
    }, [showing]);
    return top;
}

function Note({
    text,
    tone,
    onClose,
    onHold,
}: {
    text: string;
    tone: Tone;
    onClose: () => void;
    onHold?: (held: boolean) => void;
}) {
    return (
        <div
            onMouseEnter={() => onHold?.(true)}
            onMouseLeave={() => onHold?.(false)}
            onFocus={() => onHold?.(true)}
            onBlur={() => onHold?.(false)}
            className={`toast pointer-events-auto flex max-w-sm items-start gap-3 rounded-md px-4 py-3 text-sm shadow-pop ring-1 ${tones[tone]}`}
        >
            <p aria-hidden className="flex-1">
                {text}
            </p>
            <button
                type="button"
                aria-label={`Dismiss: ${text}`}
                onClick={onClose}
                className="-mt-1 -mr-1 inline-flex min-h-6 min-w-6 items-center justify-center rounded-sm hover:bg-surface/60"
            >
                ✕
            </button>
        </div>
    );
}
