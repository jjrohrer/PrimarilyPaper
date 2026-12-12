import { Link } from '@inertiajs/react';
import { useEffect, useId, useLayoutEffect, useRef, useState } from 'react';

import { canonical, sha256Hex } from './canonical';
import type { Fingerprint } from './types';

type Check = 'checking' | 'verified' | 'mismatch' | 'unchecked';

/**
 * (ai) A certificate badge for a fingerprint. When the page has the text (`fingerprint.text`), the browser hashes it
 * itself each time the badge is shown and compares the result with the recorded fingerprint, so "Verified" is a check
 * run here and now, not our say-so. Hover it for what was checked, or click (Enter, Space) to keep the details open:
 * a disclosure, not a tooltip, since the details hold a link that keyboard users must be able to reach (A11Y-43).
 * Escape, a click elsewhere, or focus leaving the badge and its details closes them.
 */
export function VerifiedBadge({
    fingerprint,
    what = 'this version',
    above = false,
}: {
    fingerprint: Fingerprint;
    what?: string;
    /** (ai) Open the details above the badge, where something below mustn't be covered (the printout's randomart). */
    above?: boolean;
}) {
    const [check, setCheck] = useState<Check>(fingerprint.text === undefined ? 'unchecked' : 'checking');
    const [hovered, setHovered] = useState(false);
    const [pinned, setPinned] = useState(false);
    const open = hovered || pinned;
    const close = () => {
        setHovered(false);
        setPinned(false);
    };
    const tip = useId();
    const button = useRef<HTMLButtonElement>(null);
    // (ai) The details panel lines up with the badge but stays on screen: it starts right-aligned and shifts to fit
    // between 16px margins, wherever the badge sits (A11Y-34).
    const box = useRef<HTMLSpanElement>(null);
    const [left, setLeft] = useState<number | null>(null);
    useLayoutEffect(() => {
        if (!open) return;
        const at = box.current?.getBoundingClientRect();
        if (!at) return;
        const width = Math.min(320, window.innerWidth - 32);
        const start = above ? at.left : at.right - width;
        const fitted = Math.min(Math.max(start, 16), window.innerWidth - 16 - width);
        setLeft(fitted - at.left);
    }, [open, above]);
    useEffect(() => {
        if (!pinned) return;
        const away = (event: MouseEvent) => {
            if (!box.current?.contains(event.target as Node)) close();
        };
        document.addEventListener('mousedown', away);
        return () => document.removeEventListener('mousedown', away);
    }, [pinned]);

    useEffect(() => {
        if (fingerprint.text === undefined) {
            setCheck('unchecked');
            return;
        }
        let live = true;
        setCheck('checking');
        void sha256Hex(canonical(fingerprint.text)).then((hash) => {
            if (!live) return;
            setCheck(hash === null ? 'unchecked' : hash === fingerprint.hash ? 'verified' : 'mismatch');
        });
        return () => {
            live = false;
        };
    }, [fingerprint.text, fingerprint.hash]);

    const look = {
        checking: { label: 'Checking…', tone: 'bg-surface-muted text-ink-2 ring-line' },
        verified: { label: 'Fingerprint matches', tone: 'bg-success-soft text-success-ink ring-success-line' },
        mismatch: { label: 'Fingerprint mismatch', tone: 'bg-danger-soft text-danger-ink ring-danger-line' },
        unchecked: { label: 'Fingerprint', tone: 'bg-surface-muted text-ink-2 ring-line' },
    }[check];

    return (
        <span
            ref={box}
            className="relative inline-block"
            onMouseEnter={() => setHovered(true)}
            onMouseLeave={() => setHovered(false)}
            onBlur={(event) => {
                if (!box.current?.contains(event.relatedTarget as Node | null)) close();
            }}
            onKeyDown={(event) => {
                if (event.key !== 'Escape' || !open) return;
                close();
                button.current?.focus();
            }}
        >
            <button
                ref={button}
                type="button"
                aria-expanded={open}
                aria-controls={tip}
                onClick={() => {
                    setPinned(!pinned);
                    if (pinned) setHovered(false);
                }}
                className={`inline-flex min-h-7 items-center gap-1.5 rounded-full px-2.5 py-0.5 text-xs font-medium ring-1 ${look.tone}`}
            >
                <Seal check={check} />
                {look.label}
            </button>
            <span
                id={tip}
                hidden={!open}
                style={left === null ? undefined : { left }}
                className={`absolute z-30 w-80 ${above ? 'bottom-full mb-2' : 'mt-2'} ${left === null ? (above ? 'left-0' : 'right-0') : ''} max-w-[calc(100vw-2rem)] rounded-md bg-surface p-3 text-left text-xs leading-relaxed text-ink-2 shadow-pop ring-1 ring-line-soft`}
            >
                <span className="block font-semibold text-ink">
                    {check === 'verified'
                        ? 'Fingerprint checked in your browser'
                        : check === 'mismatch'
                          ? 'The text does not match its fingerprint'
                          : check === 'checking'
                            ? 'Checking the fingerprint…'
                            : 'SHA-256 fingerprint'}
                </span>
                <span className="mt-1 block">
                    {check === 'verified' &&
                        `Your browser computed the SHA-256 fingerprint of the text of ${what} that this page loaded from PrincipallyPaper, and it matches the recorded fingerprint. This checks the page's data, not a copy, a screenshot or a saved page; to check a copy you were sent, use Verify a copy.`}
                    {check === 'mismatch' &&
                        `The text of ${what} that this page loaded does not produce its recorded SHA-256 fingerprint. Do not rely on this page; contact the sender.`}
                    {check === 'checking' && 'Computing the SHA-256 fingerprint of the text in your browser.'}
                    {check === 'unchecked' &&
                        (fingerprint.text === undefined
                            ? 'The fingerprint identifies the exact text. To check a copy against it, use Verify a copy.'
                            : 'This browser cannot compute SHA-256 (Web Crypto is unavailable), so the fingerprint was not checked.')}
                </span>
                <span className="mt-2 block font-mono text-xs break-all text-ink">{fingerprint.hash}</span>
                <Link href={`/verify/${fingerprint.hash}`} className="mt-2 inline-block underline">
                    Verify a copy
                </Link>
            </span>
        </span>
    );
}

/** (ai) A small rosette: a certificate seal when verified, a cross on a mismatch, a plain seal otherwise. */
function Seal({ check }: { check: Check }) {
    return (
        <svg
            aria-hidden
            viewBox="0 0 16 16"
            className="size-3.5 shrink-0"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.5"
        >
            <path d="M8 1.5l1.6 1.2 2-.2.7 1.9 1.7 1.1-.6 1.9.6 1.9-1.7 1.1-.7 1.9-2-.2L8 13.3l-1.6-1.2-2 .2-.7-1.9L2 9.3l.6-1.9L2 5.5l1.7-1.1.7-1.9 2 .2z" />
            {check === 'verified' && <path d="M5.6 7.6l1.6 1.6 3.2-3.2" />}
            {check === 'mismatch' && <path d="M6 5.6l4 4M10 5.6l-4 4" />}
        </svg>
    );
}
