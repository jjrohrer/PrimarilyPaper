import { useEffect, useState } from 'react';

import { SegmentedControl } from '../ui';
import { CONCEPTS } from './concepts';

const REMEMBER = 'explainer:concept';
const COLLAPSED = 'explainer:collapsed';

function stored(key: string): string | null {
    try {
        return window.localStorage.getItem(key);
    } catch {
        return null;
    }
}

function store(key: string, value: string) {
    try {
        window.localStorage.setItem(key, value);
    } catch {
        // (ai) Private windows can refuse storage; the carousel just starts at the first picture.
    }
}

/**
 * (ai) One idea, five pictures, one at a time: "you don't edit the standard; you fill in a Cover Page and list your
 * Changes". The headline stays put while the picture changes, so switching feels like another angle on the same
 * thing, not five lessons. Switch with the named control, ‹ ›, or the arrow keys. It remembers the last picture
 * looked at and whether it was folded away (this browser only).
 */
export function ExplainerCarousel({ collapsible = true }: { collapsible?: boolean }) {
    const [key, setKey] = useState(CONCEPTS[0].key);
    // (ai) Folded by default: it fills a screen, and a usability test found it in the way on every page. It opens
    // when someone asks, and stays open for them (this browser) if they leave it open.
    const [open, setOpen] = useState(!collapsible);
    useEffect(() => {
        const remembered = stored(REMEMBER);
        if (remembered && CONCEPTS.some((concept) => concept.key === remembered)) setKey(remembered);
        if (collapsible && stored(COLLAPSED) === '0') setOpen(true);
    }, [collapsible]);

    const index = CONCEPTS.findIndex((concept) => concept.key === key);
    const concept = CONCEPTS[index];
    const go = (next: string) => {
        setKey(next);
        store(REMEMBER, next);
    };
    const step = (by: number) => go(CONCEPTS[(index + by + CONCEPTS.length) % CONCEPTS.length].key);
    const fold = (next: boolean) => {
        setOpen(next);
        store(COLLAPSED, next ? '0' : '1');
    };

    if (!open) {
        return (
            <button
                type="button"
                onClick={() => fold(true)}
                className="mb-6 flex w-full items-center gap-2 rounded-lg border border-indigo-200 bg-indigo-50/60 px-4 py-2.5 text-left text-sm text-indigo-900 hover:bg-indigo-50"
            >
                <span aria-hidden>▸</span>
                <span className="font-medium">How agreements on standard terms work</span>
                <span className="text-indigo-700/70">(optional, 1 minute)</span>
                <span className="text-indigo-700/70">· {CONCEPTS.length} ways to picture it</span>
            </button>
        );
    }

    return (
        <section
            aria-roledescription="carousel"
            aria-label="How agreements on standard terms work"
            tabIndex={-1}
            onKeyDown={(event) => {
                if (event.target instanceof HTMLElement && event.target.closest('[role=radiogroup]')) return;
                if (event.key === 'ArrowRight') step(1);
                if (event.key === 'ArrowLeft') step(-1);
            }}
            className="mb-8 rounded-xl border border-indigo-200 bg-indigo-50/40 outline-none"
        >
            <header className="flex flex-wrap items-start justify-between gap-3 px-5 pt-4">
                <div className="min-w-0">
                    <h2 className="text-base font-semibold text-stone-900">How agreements on standard terms work</h2>
                    <p className="mt-0.5 max-w-2xl text-sm text-stone-700">
                        You don&apos;t edit the standard contract. You fill in a <strong>Cover Page</strong> and list
                        your <strong>Changes</strong>, which win, so the other side only reads what&apos;s new.
                    </p>
                </div>
                {collapsible && (
                    <button
                        type="button"
                        onClick={() => fold(false)}
                        className="rounded px-2 py-1 text-xs text-stone-500 hover:bg-white hover:text-stone-900"
                    >
                        Hide
                    </button>
                )}
            </header>

            <div className="flex flex-wrap items-center gap-3 px-5 pt-4">
                <span className="text-xs font-medium text-stone-500">Picture it as</span>
                <div className="max-w-full overflow-x-auto">
                    <SegmentedControl
                        label="Picture it as"
                        options={CONCEPTS.map((each) => ({ value: each.key, label: each.label }))}
                        value={key}
                        onChange={go}
                    />
                </div>
            </div>

            <div className="mx-5 my-4 rounded-lg bg-white ring-1 ring-indigo-100">
                <div className="px-5 pt-4" aria-live="polite">
                    <p className="font-semibold">{concept.title}</p>
                    <p className="mt-0.5 text-sm text-stone-600">{concept.caption}</p>
                </div>
                <div
                    key={concept.key}
                    className="explainer-slide flex items-center overflow-hidden px-5 py-6 md:min-h-[30rem] [&>*]:w-full"
                >
                    <concept.Picture />
                </div>
            </div>

            <footer className="flex items-center justify-between gap-3 px-5 pb-4 text-sm">
                <button
                    type="button"
                    onClick={() => step(-1)}
                    className="rounded-md px-2 py-1 text-stone-600 hover:bg-white hover:text-stone-900"
                >
                    ‹ {CONCEPTS[(index - 1 + CONCEPTS.length) % CONCEPTS.length].label}
                </button>
                <span className="flex items-center gap-1.5" aria-label={`${index + 1} of ${CONCEPTS.length}`}>
                    {CONCEPTS.map((each) => (
                        <span
                            key={each.key}
                            aria-hidden
                            className={`size-1.5 rounded-full ${each.key === key ? 'bg-indigo-600' : 'bg-indigo-200'}`}
                        />
                    ))}
                </span>
                <button
                    type="button"
                    onClick={() => step(1)}
                    className="rounded-md px-2 py-1 text-stone-600 hover:bg-white hover:text-stone-900"
                >
                    {CONCEPTS[(index + 1) % CONCEPTS.length].label} ›
                </button>
            </footer>
        </section>
    );
}
