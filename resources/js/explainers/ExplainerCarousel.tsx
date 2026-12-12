import { useEffect, useRef, useState } from 'react';

import { Button, SegmentedControl } from '../ui';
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
    // (ai) Opening moves focus into the explainer (A11Y-2); closing leaves it on the title row that closed it.
    const section = useRef<HTMLElement>(null);
    const moved = useRef(false);
    useEffect(() => {
        if (!moved.current) return;
        if (open) section.current?.focus();
    }, [open]);
    const fold = (next: boolean) => {
        moved.current = true;
        setOpen(next);
        store(COLLAPSED, next ? '0' : '1');
    };

    // (ai) JJ: a disclosure keeps its title when opened, so the same row reads "How does this work?" open or closed
    // and is the toggle; only ▸/▾ flips.
    const toggle = collapsible && (
        <Button
            variant="quiet"
            aria-expanded={open}
            aria-controls="explainer-carousel"
            onClick={() => fold(!open)}
            className={`w-full justify-start rounded-lg border border-accent-line bg-accent-soft/60 px-4 py-2.5 text-accent-strong hover:bg-accent-soft hover:text-accent-strong ${open ? 'rounded-b-none border-b-0' : ''}`}
        >
            <span aria-hidden>{open ? '▾' : '▸'}</span>
            <span className="font-medium">How does this work?</span>
        </Button>
    );

    // (ai) The same wrapper either way, so the title row stays mounted and keeps focus when it closes the explainer.
    if (!open) return <div className="mb-6">{toggle}</div>;

    return (
        <div className="mb-8">
            {toggle}
            <section
                ref={section}
                id="explainer-carousel"
                aria-roledescription="carousel"
                aria-label="How does this work?"
                tabIndex={-1}
                onKeyDown={(event) => {
                    if (event.target instanceof HTMLElement && event.target.closest('[role=radiogroup]')) return;
                    if (event.key === 'ArrowRight') step(1);
                    if (event.key === 'ArrowLeft') step(-1);
                }}
                className={`border border-accent-line bg-accent-soft/40 outline-none ${collapsible ? 'rounded-b-lg' : 'rounded-lg'}`}
            >
                <header className="px-5 pt-4">
                    <h2 className="text-base font-semibold text-ink">How agreements on standard terms work</h2>
                    <p className="mt-0.5 max-w-2xl text-sm text-ink-2">
                        You don&apos;t edit the standard contract. You fill in a <strong>Cover Page</strong> and list
                        your <strong>Changes</strong>, which win, so the other side only reads what&apos;s new.
                    </p>
                </header>

                <div className="flex flex-wrap items-center gap-3 px-5 pt-4">
                    <span className="text-xs font-medium text-ink-3">Picture it as</span>
                    <div className="max-w-full overflow-x-auto">
                        <SegmentedControl
                            label="Picture it as"
                            options={CONCEPTS.map((each) => ({ value: each.key, label: each.label }))}
                            value={key}
                            onChange={go}
                        />
                    </div>
                </div>

                <div className="mx-5 my-4 rounded-lg bg-surface ring-1 ring-accent-line">
                    <div className="px-5 pt-4" aria-live="polite">
                        <p className="font-semibold">{concept.title}</p>
                        <p className="mt-0.5 text-sm text-ink-2">{concept.caption}</p>
                    </div>
                    <div
                        key={concept.key}
                        className="explainer-slide flex items-center overflow-hidden px-5 py-6 md:min-h-[30rem] [&>*]:w-full"
                    >
                        <concept.Picture />
                    </div>
                </div>

                <footer className="flex items-center justify-between gap-3 px-5 pb-4 text-sm">
                    <Button variant="quiet" onClick={() => step(-1)}>
                        ‹ {CONCEPTS[(index - 1 + CONCEPTS.length) % CONCEPTS.length].label}
                    </Button>
                    <span className="flex items-center gap-1.5" aria-label={`${index + 1} of ${CONCEPTS.length}`}>
                        {CONCEPTS.map((each) => (
                            <span
                                key={each.key}
                                aria-hidden
                                className={`size-1.5 rounded-full ${each.key === key ? 'bg-accent' : 'bg-accent-line'}`}
                            />
                        ))}
                    </span>
                    <Button variant="quiet" onClick={() => step(1)}>
                        {CONCEPTS[(index + 1) % CONCEPTS.length].label} ›
                    </Button>
                </footer>
            </section>
        </div>
    );
}
