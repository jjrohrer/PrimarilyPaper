import { useState } from 'react';

/**
 * (ai) Text meant to be copied and pasted (a command, a ready-made AI request): shown in a box with a copy icon at its
 * top right. Clicking copies it and shows "Copied" for a moment. Use it wherever the point is to paste something.
 */
export function CopyBox({
    text,
    wrap = false,
    label = 'Copy',
    name = 'Text to copy',
}: {
    text: string;
    wrap?: boolean;
    label?: string;
    /** (ai) What the box holds, for screen readers when it scrolls; make it unique on the page (A11Y-25). */
    name?: string;
}) {
    const [copied, setCopied] = useState(false);
    const copy = () =>
        void navigator.clipboard?.writeText(text).then(() => {
            setCopied(true);
            window.setTimeout(() => setCopied(false), 1600);
        });

    return (
        <div className="relative">
            <pre
                // (ai) A box that scrolls sideways must be reachable by keyboard to scroll it (A11Y-20).
                tabIndex={wrap ? undefined : 0}
                role={wrap ? undefined : 'region'}
                aria-label={wrap ? undefined : name}
                className={`rounded-md focus-visible:outline-2 focus-visible:outline-accent bg-surface py-2 pr-24 pl-3 font-mono text-xs ring-1 ring-line-soft ${wrap ? 'whitespace-pre-wrap' : 'overflow-x-auto'}`}
            >
                {text}
            </pre>
            <button
                type="button"
                onClick={copy}
                aria-label={copied ? 'Copied' : label}
                title={label}
                className="absolute top-1 right-1 flex items-center gap-1 rounded-sm px-1.5 py-1 text-xs text-ink-3 hover:bg-surface-muted hover:text-ink"
            >
                {copied ? (
                    <>
                        <svg aria-hidden viewBox="0 0 20 20" fill="currentColor" className="size-4 text-success-ink">
                            <path d="M16.7 5.3a1 1 0 0 1 0 1.4l-8 8a1 1 0 0 1-1.4 0l-4-4a1 1 0 1 1 1.4-1.4L8 12.6l7.3-7.3a1 1 0 0 1 1.4 0Z" />
                        </svg>
                        <span className="font-medium text-success-ink">Copied</span>
                    </>
                ) : (
                    <svg
                        aria-hidden
                        viewBox="0 0 20 20"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="1.6"
                        className="size-4"
                    >
                        <rect x="7" y="7" width="10" height="10" rx="1.5" />
                        <path d="M13 7V4.5A1.5 1.5 0 0 0 11.5 3h-7A1.5 1.5 0 0 0 3 4.5v7A1.5 1.5 0 0 0 4.5 13H7" />
                    </svg>
                )}
                {!copied && <span>{label}</span>}
            </button>
        </div>
    );
}
