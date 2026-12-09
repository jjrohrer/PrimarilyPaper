import { useState, type ReactNode } from 'react';
import { StickyNote } from '../ui';

/**
 * (ai) Five ways of picturing one idea: an agreement on standard terms uses the standard unedited, fills in a Cover
 * Page, and lists its Changes on top (which win). Different pictures land with different people, so the
 * ExplainerCarousel offers them all, one at a time. Sample values only.
 */

export interface ExplainerConcept {
    key: string;
    /** (ai) Short name for the switcher. */
    label: string;
    title: string;
    caption: string;
    /** (ai) Where this picture fits best on its own. */
    bestFor: string;
    Picture: () => ReactNode;
}

export const CONCEPTS: ExplainerConcept[] = [
    {
        key: 'stack',
        label: 'Layers',
        title: 'Three layers: the top one wins',
        caption:
            'The bottom sheet is the same for everyone and locked. Your deal sits on it, and your few Changes on top. Hover to pull the layers apart.',
        bestFor: 'The agreement page header, where the three parts are right below.',
        Picture: () => <Stack />,
    },
    {
        key: 'blanks',
        label: 'Blanks',
        title: 'Like a form: the words stay, the blanks change',
        caption:
            'The printed terms never change; your Cover Page fills their blanks. Hover a value to see every place the terms use it.',
        bestFor: 'The Cover Page panel itself, and the template preview.',
        Picture: () => <Blanks />,
    },
    {
        key: 'pages',
        label: 'Pages to read',
        title: 'The other side reads 2 pages, not 24',
        caption:
            'A marked-up contract hides edits anywhere, so every page gets read. Standard terms are checked by fingerprint; only what is new gets read.',
        bestFor: 'Marketing and the welcome page: why anyone should work this way.',
        Picture: () => <Reading />,
    },
    {
        key: 'notes',
        label: 'Sticky notes',
        title: "You don't write in a published book",
        caption:
            'You stick notes on it. Each Change says which section it is stuck to and what is different. Click a note to see its page.',
        bestFor: 'Explaining Changes: what they are and how they point at a section.',
        Picture: () => <StickyNotes />,
    },
    {
        key: 'software',
        label: 'Like software',
        title: 'Depend on a version, configure it, patch it',
        caption:
            'For technical readers: the standard is a pinned dependency, the Cover Page is its settings, and Changes are small patches. You never fork it.',
        bestFor: 'The MCP / API docs and developer-minded customers.',
        Picture: () => <Software />,
    },
];

/** (ai) Faux text: grey bars of varying width, standing in for lines of a contract. */
function Lines({ count, tone = 'bg-line-soft', seed = 0 }: { count: number; tone?: string; seed?: number }) {
    return (
        <div className="space-y-1.5">
            {Array.from({ length: count }, (_, index) => (
                <div
                    key={index}
                    className={`h-1.5 rounded-full ${tone}`}
                    style={{ width: `${60 + ((index * 37 + seed * 13) % 40)}%` }}
                />
            ))}
        </div>
    );
}

export function Lock({ className = 'size-4' }: { className?: string }) {
    return (
        <svg aria-hidden viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className={className}>
            <rect x="4" y="9" width="12" height="8" rx="1.5" />
            <path d="M7 9V6.5a3 3 0 0 1 6 0V9" />
        </svg>
    );
}

/* ---------- A. The stack ---------- */

export function Stack() {
    const [open, setOpen] = useState(false);
    const lift = (step: number) => ({
        transform: open ? `translate(${step * 90}px, ${-step * 84}px)` : `translate(${step * 72}px, ${-step * 66}px)`,
    });

    return (
        <div className="grid items-center gap-8 md:grid-cols-[minmax(0,1fr)_16rem]">
            <div
                className="relative mx-auto h-[27rem] w-full max-w-md"
                onMouseEnter={() => setOpen(true)}
                onMouseLeave={() => setOpen(false)}
                onFocus={() => setOpen(true)}
                onBlur={() => setOpen(false)}
                tabIndex={0}
                aria-label="Three layers: Standard Terms at the bottom, Cover Page, Changes on top"
            >
                <div
                    className="absolute bottom-0 left-0 h-64 w-64 rounded-lg border border-line bg-surface-muted p-4 shadow-raised transition-transform duration-500"
                    style={lift(0)}
                >
                    <p className="mb-1 flex items-center gap-1.5 text-xs font-semibold text-ink-2">
                        <Lock className="size-3.5" /> Standard Terms
                    </p>
                    <p className="mb-3 text-xs text-ink-3">Common Paper · same for everyone</p>
                    <Lines count={14} tone="bg-line" />
                </div>
                <div
                    className="absolute bottom-0 left-0 h-48 w-56 rounded-lg border border-accent-line bg-surface p-4 shadow-pop transition-transform duration-500"
                    style={lift(1)}
                >
                    <p className="mb-3 text-xs font-semibold text-accent-strong">Cover Page · your deal</p>
                    {['Provider', 'Customer', 'Effective Date', 'Governing Law', 'Fees'].map((field) => (
                        <div key={field} className="mb-1.5 flex items-center gap-2 text-xs">
                            <span className="w-20 text-ink-3">{field}</span>
                            <span className="h-3 flex-1 rounded-sm bg-accent-soft" />
                        </div>
                    ))}
                </div>
                <div
                    className="absolute bottom-0 left-0 w-44 rotate-2 rounded-md bg-warning-line p-3 shadow-pop transition-transform duration-500"
                    style={lift(2)}
                >
                    <p className="mb-1 text-xs font-semibold text-warning-ink">Changes</p>
                    <p className="text-xs leading-snug text-warning-ink">§4.3 → pay in 45 days</p>
                    <p className="text-xs leading-snug text-warning-ink">§8.1 → higher cap for data breaches</p>
                </div>
            </div>
            <ol className="space-y-3 text-sm">
                <li>
                    <span className="font-semibold">Top: Changes.</span> The few things this deal does differently.{' '}
                    <span className="text-warning-ink">They win.</span>
                </li>
                <li>
                    <span className="font-semibold">Middle: Cover Page.</span> Names, dates, money, which law.
                </li>
                <li>
                    <span className="font-semibold">Bottom: Standard Terms.</span> Published, lawyer-written, and the
                    same for everyone, so nobody edits or re-reads it.
                </li>
                <li className="text-xs text-ink-3">Read it from the top down: whatever sits higher wins.</li>
            </ol>
        </div>
    );
}

/* ---------- B. Fill in the blanks ---------- */

const BLANKS = [
    { term: 'Provider', value: 'Northwind Analytics', color: 'bg-info-soft ring-info-line text-info-ink' },
    { term: 'Customer', value: 'Acme Legal', color: 'bg-success-soft ring-success-line text-success-ink' },
    { term: 'Subscription Period', value: '12 months', color: 'bg-accent-soft ring-accent-line text-accent-strong' },
    { term: 'Governing Law', value: 'Delaware', color: 'bg-danger-soft ring-danger-line text-danger-ink' },
];

export function Blanks() {
    const [hover, setHover] = useState<string | null>(null);
    const Term = ({ name }: { name: string }) => {
        const blank = BLANKS.find((each) => each.term === name)!;
        const lit = hover === null || hover === name;
        return (
            <span
                className={`rounded-sm px-1 ring-1 transition ${blank.color} ${lit ? 'opacity-100' : 'opacity-30'} ${hover === name ? 'ring-2' : ''}`}
            >
                {name}
            </span>
        );
    };

    return (
        <div className="grid gap-6 md:grid-cols-[16rem_minmax(0,1fr)]">
            <div className="rounded-lg border border-accent-line bg-surface p-4 shadow-raised">
                <p className="mb-3 text-sm font-semibold text-accent-strong">Cover Page (you fill this in)</p>
                <ul className="space-y-2">
                    {BLANKS.map((blank) => (
                        <li
                            key={blank.term}
                            onMouseEnter={() => setHover(blank.term)}
                            onMouseLeave={() => setHover(null)}
                            className={`cursor-default rounded-md px-2 py-1.5 text-sm ring-1 ${blank.color}`}
                        >
                            <span className="block text-xs opacity-70">{blank.term}</span>
                            <span className="font-medium">{blank.value}</span>
                        </li>
                    ))}
                </ul>
            </div>
            <div className="rounded-lg border border-line bg-surface-muted p-5 text-sm leading-7 text-ink-2">
                <p className="mb-2 flex items-center gap-1.5 text-xs font-semibold text-ink-3">
                    <Lock className="size-3.5" /> Standard Terms: printed, never changed
                </p>
                <p>
                    <strong>5.1</strong> For each Order Form, the Agreement will continue through the{' '}
                    <Term name="Subscription Period" /> and automatically renew unless <Term name="Customer" /> or{' '}
                    <Term name="Provider" /> gives notice…
                </p>
                <p className="mt-2">
                    <strong>4.3</strong> <Term name="Customer" /> will pay <Term name="Provider" /> Fees and taxes in
                    U.S. Dollars…
                </p>
                <p className="mt-2">
                    <strong>12.3</strong> The <Term name="Governing Law" /> will govern all interpretations and disputes
                    about this Agreement…
                </p>
                <p className="mt-4 text-xs text-ink-3">
                    The words stay put; the colored blanks take your Cover Page values.
                </p>
            </div>
        </div>
    );
}

/* ---------- C. What the other side reads ---------- */

function Thumb({ tone, children }: { tone: string; children?: ReactNode }) {
    return (
        <div className={`relative h-14 w-10 rounded-sm border p-1 ${tone}`}>
            <div className="space-y-1">
                {[70, 90, 60, 85, 75].map((width, index) => (
                    <div
                        key={index}
                        className="h-0.5 rounded-sm bg-current opacity-30"
                        style={{ width: `${width}%` }}
                    />
                ))}
            </div>
            {children}
        </div>
    );
}

export function Reading() {
    const pages = Array.from({ length: 24 }, (_, index) => index);
    const marked = new Set([2, 5, 6, 9, 13, 14, 18, 21]);

    return (
        <div className="grid gap-8 md:grid-cols-2">
            <div>
                <p className="mb-1 font-semibold">The usual way: a marked-up contract</p>
                <p className="mb-4 text-sm text-ink-2">Every page might hide an edit, so they read every page.</p>
                <div className="flex flex-wrap gap-1.5">
                    {pages.map((page) => (
                        <Thumb key={page} tone="border-line bg-surface text-ink-3">
                            {marked.has(page) && (
                                <span className="absolute inset-x-1 top-5 h-1 -rotate-6 rounded-sm bg-danger-ink" />
                            )}
                        </Thumb>
                    ))}
                </div>
                <Meter pages={24} label="24 pages to read" tone="bg-danger-ink" />
            </div>
            <div>
                <p className="mb-1 font-semibold">On standard terms</p>
                <p className="mb-4 text-sm text-ink-2">
                    The standard is checked by fingerprint, not by reading. Only what&apos;s new gets read.
                </p>
                <div className="flex flex-wrap items-end gap-1.5">
                    <Thumb tone="border-accent bg-accent-soft text-accent">
                        <span className="absolute -top-2 -right-2 rounded-sm bg-accent px-1 text-xs text-on-action">
                            Cover
                        </span>
                    </Thumb>
                    <Thumb tone="border-warning-line bg-warning-soft text-warning-ink">
                        <span className="absolute -top-2 -right-2 rounded-sm bg-warning-ink px-1 text-xs text-on-action">
                            Changes
                        </span>
                    </Thumb>
                    <div className="relative ml-2 flex flex-wrap gap-1 rounded-md bg-surface-muted p-1.5 opacity-60">
                        {pages.slice(0, 22).map((page) => (
                            <div key={page} className="h-7 w-5 rounded-sm border border-line bg-surface" />
                        ))}
                        <span className="absolute inset-0 flex items-center justify-center">
                            <span className="rounded-full bg-success-ink px-2 py-0.5 text-xs font-medium text-on-action shadow-raised">
                                ✓ Identical to the published Common Paper text
                            </span>
                        </span>
                    </div>
                </div>
                <Meter pages={2} label="2 pages to read" tone="bg-success-ink" />
            </div>
        </div>
    );
}

function Meter({ pages, label, tone }: { pages: number; label: string; tone: string }) {
    return (
        <div className="mt-4">
            <div className="h-2 rounded-full bg-surface-muted">
                <div className={`h-2 rounded-full ${tone}`} style={{ width: `${(pages / 24) * 100}%` }} />
            </div>
            <p className="mt-1 text-sm font-medium">{label}</p>
        </div>
    );
}

/* ---------- D. Sticky notes ---------- */

const NOTES = [
    { id: 'n1', section: '4.3', title: 'Payment', note: 'Pay within 45 days, not 30.', top: '28%' },
    { id: 'n2', section: '8.1', title: 'Liability Cap', note: 'Data breaches: cap is 3× instead.', top: '62%' },
];

export function StickyNotes() {
    const [chosen, setChosen] = useState<string | null>('n1');

    return (
        <div className="grid items-center gap-8 md:grid-cols-[minmax(0,1fr)_18rem]">
            <div className="relative mx-auto h-72 w-full max-w-lg">
                <div className="absolute inset-y-0 left-0 w-1/2 rounded-l-lg border border-line bg-surface-muted p-4 shadow-raised">
                    <p className="mb-2 flex items-center gap-1 text-xs font-semibold text-ink-3">
                        <Lock className="size-3" /> Common Paper CSA
                    </p>
                    <Lines count={13} tone="bg-line" seed={1} />
                </div>
                <div className="absolute inset-y-0 right-0 w-1/2 rounded-r-lg border border-line bg-surface-muted p-4 shadow-raised">
                    <Lines count={14} tone="bg-line" seed={2} />
                </div>
                {NOTES.map((note) => (
                    <div key={note.id}>
                        <div
                            className={`pointer-events-none absolute left-4 h-3 w-[44%] rounded-sm transition ${chosen === note.id ? 'bg-warning-line/70' : 'bg-transparent'}`}
                            style={{ top: note.top }}
                        />
                        <StickyNote
                            chosen={chosen === note.id}
                            onClick={() => setChosen(chosen === note.id ? null : note.id)}
                            className="absolute -right-6"
                            style={{ top: `calc(${note.top} - 1.25rem)` }}
                        >
                            <span className="block font-semibold">
                                §{note.section} {note.title}
                            </span>
                            {note.note}
                        </StickyNote>
                    </div>
                ))}
            </div>
            <div className="text-sm">
                <p className="font-semibold">You don&apos;t write in a published book.</p>
                <p className="mt-1 text-ink-2">
                    Everyone has the same printing. Your Changes are notes stuck to a page: they say which section, and
                    what&apos;s different. Anyone can see exactly what you changed, and that everything else is as
                    published.
                </p>
                {chosen && (
                    <p className="mt-3 rounded-md bg-warning-soft px-3 py-2 text-warning-ink ring-1 ring-warning-line">
                        Stuck to Section {NOTES.find((note) => note.id === chosen)?.section}. The printed words stay
                        readable underneath.
                    </p>
                )}
            </div>
        </div>
    );
}

/* ---------- E. Software ---------- */

export function Software() {
    return (
        <div className="grid gap-6 md:grid-cols-[minmax(0,1fr)_17rem]">
            <pre className="overflow-x-auto rounded-lg bg-action p-5 font-mono text-xs leading-6 text-accent-line">
                <span className="text-accent-line"># acme-cloud-service.agreement</span>
                {'\n'}
                <span className="text-info-line">standard</span>
                {' = "commonpaper/cloud-service@<version>"   '}
                <span className="text-accent-line"># pinned by its hash (illustrative)</span>
                {'\n\n'}
                <span className="text-accent">[cover]</span>
                {
                    '\nProvider        = "Northwind Analytics, Inc."\nCustomer        = "Acme Legal LLP"\nEffective Date  = 2027-01-01\nGoverning Law   = "Delaware"\n\n'
                }
                <span className="text-warning-line">[[changes]]</span>
                {'\nreplaces = "4.3"\ntext     = "Customer will pay invoices within 45 days."\n\n'}
                <span className="text-warning-line">[[changes]]</span>
                {'\nadds_to  = "8.1"\ntext     = "Data-breach claims are capped at 3× the General Cap Amount."'}
            </pre>
            <dl className="space-y-3 text-sm">
                <div>
                    <dt className="font-semibold text-info-ink">Dependency, pinned</dt>
                    <dd className="text-ink-2">
                        Like a library version: everyone on that version has identical text, proved by its hash.
                    </dd>
                </div>
                <div>
                    <dt className="font-semibold text-accent">Configuration</dt>
                    <dd className="text-ink-2">The Cover Page: settings the standard expects you to provide.</dd>
                </div>
                <div>
                    <dt className="font-semibold text-warning-ink">Patches</dt>
                    <dd className="text-ink-2">Small, named, reviewable. You never fork the library.</dd>
                </div>
            </dl>
        </div>
    );
}
