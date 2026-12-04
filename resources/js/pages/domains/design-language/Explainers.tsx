import { Link } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import { Page } from '../../../ui';

/**
 * (ai) Candidate explainers for agreements on standard terms: the standard is used unedited, the Cover Page fills in
 * the deal, and Changes say what's different (and win). Each concept is a self-contained drawing so one can be
 * picked and moved into the product (the agreement page, the template list, onboarding).
 */
export default function Explainers() {
    return (
        <Page eyebrow="Admin · Design language · Explainer concepts" title="How do we explain standard terms?">
            <p className="mb-8 max-w-3xl text-stone-600">
                Five ways to get one idea across: <strong>you don&apos;t edit the standard contract</strong>. You fill
                in a Cover Page and list your Changes on top, so the other side only reads what&apos;s new. Hover and
                click; they move. Compare with the{' '}
                <Link href="/admin/ui/agreement" className="underline">
                    agreement page mockup
                </Link>
                .
            </p>
            <div className="space-y-10">
                <Concept
                    letter="A"
                    name="The stack"
                    pitch="Three layers on a desk. The bottom one is the same for everyone and locked; what's on top wins. Hover to pull the layers apart."
                    bestFor="The agreement page header, where the three parts are right below."
                >
                    <Stack />
                </Concept>
                <Concept
                    letter="B"
                    name="Fill in the blanks"
                    pitch="Like a lease form: the printed words never change, the blanks do. Hover a Cover Page value to see every place the terms use it."
                    bestFor="The Cover Page panel itself, and the template preview."
                >
                    <Blanks />
                </Concept>
                <Concept
                    letter="C"
                    name="What the other side has to read"
                    pitch="The payoff, in pages. A marked-up contract makes them hunt through everything; ours hands them two pages and a matching fingerprint."
                    bestFor="Marketing and the welcome page: why anyone should work this way."
                >
                    <Reading />
                </Concept>
                <Concept
                    letter="D"
                    name="Sticky notes on a printed book"
                    pitch="You don't scribble in a published book; you add sticky notes. Click a note to see the page it's stuck to."
                    bestFor="Explaining Changes: what they are and how they point at a section."
                >
                    <StickyNotes />
                </Concept>
                <Concept
                    letter="E"
                    name="Like software: depend on a version, configure it, patch it"
                    pitch="For technical readers (and AI tools): an agreement is a pinned dependency plus settings plus patches. It also previews the Lockfile idea on the roadmap."
                    bestFor="The MCP / API docs and developer-minded customers."
                >
                    <Software />
                </Concept>
            </div>
        </Page>
    );
}

function Concept({
    letter,
    name,
    pitch,
    bestFor,
    children,
}: {
    letter: string;
    name: string;
    pitch: string;
    bestFor: string;
    children: ReactNode;
}) {
    return (
        <section aria-labelledby={`concept-${letter}`} className="rounded-xl border border-stone-200 bg-white">
            <header className="border-b border-stone-100 px-6 py-4">
                <h2 id={`concept-${letter}`} className="text-lg font-semibold">
                    <span className="mr-2 inline-flex size-7 items-center justify-center rounded-full bg-stone-900 text-sm text-white">
                        {letter}
                    </span>
                    {name}
                </h2>
                <p className="mt-1 text-sm text-stone-600">{pitch}</p>
                <p className="mt-1 text-xs text-stone-500">Best for: {bestFor}</p>
            </header>
            <div className="overflow-hidden px-6 py-8">{children}</div>
        </section>
    );
}

/** (ai) Faux text: grey bars of varying width, standing in for lines of a contract. */
function Lines({ count, tone = 'bg-stone-200', seed = 0 }: { count: number; tone?: string; seed?: number }) {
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

function Lock({ className = 'size-4' }: { className?: string }) {
    return (
        <svg aria-hidden viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth="1.6" className={className}>
            <rect x="4" y="9" width="12" height="8" rx="1.5" />
            <path d="M7 9V6.5a3 3 0 0 1 6 0V9" />
        </svg>
    );
}

/* ---------- A. The stack ---------- */

function Stack() {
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
                    className="absolute bottom-0 left-0 h-64 w-64 rounded-lg border border-stone-300 bg-stone-100 p-4 shadow-sm transition-transform duration-500"
                    style={lift(0)}
                >
                    <p className="mb-1 flex items-center gap-1.5 text-xs font-semibold text-stone-700">
                        <Lock className="size-3.5" /> Standard Terms
                    </p>
                    <p className="mb-3 text-[11px] text-stone-500">Common Paper · same for everyone</p>
                    <Lines count={14} tone="bg-stone-300" />
                </div>
                <div
                    className="absolute bottom-0 left-0 h-48 w-56 rounded-lg border border-indigo-300 bg-white p-4 shadow-md transition-transform duration-500"
                    style={lift(1)}
                >
                    <p className="mb-3 text-xs font-semibold text-indigo-800">Cover Page · your deal</p>
                    {['Provider', 'Customer', 'Effective Date', 'Governing Law', 'Fees'].map((field) => (
                        <div key={field} className="mb-1.5 flex items-center gap-2 text-[11px]">
                            <span className="w-20 text-stone-500">{field}</span>
                            <span className="h-3 flex-1 rounded bg-indigo-100" />
                        </div>
                    ))}
                </div>
                <div
                    className="absolute bottom-0 left-0 w-44 rotate-2 rounded-md bg-amber-200 p-3 shadow-lg transition-transform duration-500"
                    style={lift(2)}
                >
                    <p className="mb-1 text-xs font-semibold text-amber-950">Changes</p>
                    <p className="text-[11px] leading-snug text-amber-950">§4.3 → pay in 45 days</p>
                    <p className="text-[11px] leading-snug text-amber-950">§8.1 → higher cap for data breaches</p>
                </div>
            </div>
            <ol className="space-y-3 text-sm">
                <li>
                    <span className="font-semibold">Top: Changes.</span> The few things this deal does differently.{' '}
                    <span className="text-amber-700">They win.</span>
                </li>
                <li>
                    <span className="font-semibold">Middle: Cover Page.</span> Names, dates, money, which law.
                </li>
                <li>
                    <span className="font-semibold">Bottom: Standard Terms.</span> Published, lawyer-written, and the
                    same for everyone, so nobody edits or re-reads it.
                </li>
                <li className="text-xs text-stone-500">Read it from the top down: whatever sits higher wins.</li>
            </ol>
        </div>
    );
}

/* ---------- B. Fill in the blanks ---------- */

const BLANKS = [
    { term: 'Provider', value: 'Northwind Analytics', color: 'bg-sky-100 ring-sky-300 text-sky-900' },
    { term: 'Customer', value: 'Acme Legal', color: 'bg-emerald-100 ring-emerald-300 text-emerald-900' },
    { term: 'Subscription Period', value: '12 months', color: 'bg-violet-100 ring-violet-300 text-violet-900' },
    { term: 'Governing Law', value: 'Delaware', color: 'bg-rose-100 ring-rose-300 text-rose-900' },
];

function Blanks() {
    const [hover, setHover] = useState<string | null>(null);
    const Term = ({ name }: { name: string }) => {
        const blank = BLANKS.find((each) => each.term === name)!;
        const lit = hover === null || hover === name;
        return (
            <span
                className={`rounded px-1 ring-1 transition ${blank.color} ${lit ? 'opacity-100' : 'opacity-30'} ${hover === name ? 'ring-2' : ''}`}
            >
                {name}
            </span>
        );
    };

    return (
        <div className="grid gap-6 md:grid-cols-[16rem_minmax(0,1fr)]">
            <div className="rounded-lg border border-indigo-300 bg-white p-4 shadow-sm">
                <p className="mb-3 text-sm font-semibold text-indigo-800">Cover Page (you fill this in)</p>
                <ul className="space-y-2">
                    {BLANKS.map((blank) => (
                        <li
                            key={blank.term}
                            onMouseEnter={() => setHover(blank.term)}
                            onMouseLeave={() => setHover(null)}
                            className={`cursor-default rounded-md px-2 py-1.5 text-sm ring-1 ${blank.color}`}
                        >
                            <span className="block text-[11px] opacity-70">{blank.term}</span>
                            <span className="font-medium">{blank.value}</span>
                        </li>
                    ))}
                </ul>
            </div>
            <div className="rounded-lg border border-stone-300 bg-stone-50 p-5 text-sm leading-7 text-stone-700">
                <p className="mb-2 flex items-center gap-1.5 text-xs font-semibold text-stone-500">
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
                <p className="mt-4 text-xs text-stone-500">
                    The words stay put; the coloured blanks take your Cover Page values.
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
                    <div key={index} className="h-0.5 rounded bg-current opacity-30" style={{ width: `${width}%` }} />
                ))}
            </div>
            {children}
        </div>
    );
}

function Reading() {
    const pages = Array.from({ length: 24 }, (_, index) => index);
    const marked = new Set([2, 5, 6, 9, 13, 14, 18, 21]);

    return (
        <div className="grid gap-8 md:grid-cols-2">
            <div>
                <p className="mb-1 font-semibold">The usual way: a marked-up contract</p>
                <p className="mb-4 text-sm text-stone-600">Every page might hide an edit, so they read every page.</p>
                <div className="flex flex-wrap gap-1.5">
                    {pages.map((page) => (
                        <Thumb key={page} tone="border-stone-300 bg-white text-stone-500">
                            {marked.has(page) && (
                                <span className="absolute inset-x-1 top-5 h-1 -rotate-6 rounded bg-red-500" />
                            )}
                        </Thumb>
                    ))}
                </div>
                <Meter pages={24} label="24 pages to read" tone="bg-red-500" />
            </div>
            <div>
                <p className="mb-1 font-semibold">On standard terms</p>
                <p className="mb-4 text-sm text-stone-600">
                    The standard is checked by fingerprint, not by reading. Only what&apos;s new gets read.
                </p>
                <div className="flex flex-wrap items-end gap-1.5">
                    <Thumb tone="border-indigo-400 bg-indigo-50 text-indigo-700">
                        <span className="absolute -top-2 -right-2 rounded bg-indigo-600 px-1 text-[9px] text-white">
                            Cover
                        </span>
                    </Thumb>
                    <Thumb tone="border-amber-400 bg-amber-100 text-amber-800">
                        <span className="absolute -top-2 -right-2 rounded bg-amber-500 px-1 text-[9px] text-white">
                            Changes
                        </span>
                    </Thumb>
                    <div className="relative ml-2 flex flex-wrap gap-1 rounded-md bg-stone-100 p-1.5 opacity-60">
                        {pages.slice(0, 22).map((page) => (
                            <div key={page} className="h-7 w-5 rounded-sm border border-stone-300 bg-white" />
                        ))}
                        <span className="absolute inset-0 flex items-center justify-center">
                            <span className="rounded-full bg-emerald-600 px-2 py-0.5 text-xs font-medium text-white shadow">
                                ✓ Identical to the published Common Paper text
                            </span>
                        </span>
                    </div>
                </div>
                <Meter pages={2} label="2 pages to read" tone="bg-emerald-600" />
            </div>
        </div>
    );
}

function Meter({ pages, label, tone }: { pages: number; label: string; tone: string }) {
    return (
        <div className="mt-4">
            <div className="h-2 rounded-full bg-stone-100">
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

function StickyNotes() {
    const [chosen, setChosen] = useState<string | null>('n1');

    return (
        <div className="grid items-center gap-8 md:grid-cols-[minmax(0,1fr)_18rem]">
            <div className="relative mx-auto h-72 w-full max-w-lg">
                <div className="absolute inset-y-0 left-0 w-1/2 rounded-l-lg border border-stone-300 bg-stone-50 p-4 shadow-sm">
                    <p className="mb-2 flex items-center gap-1 text-[11px] font-semibold text-stone-500">
                        <Lock className="size-3" /> Common Paper CSA
                    </p>
                    <Lines count={13} tone="bg-stone-300" seed={1} />
                </div>
                <div className="absolute inset-y-0 right-0 w-1/2 rounded-r-lg border border-stone-300 bg-stone-50 p-4 shadow-sm">
                    <Lines count={14} tone="bg-stone-300" seed={2} />
                </div>
                {NOTES.map((note) => (
                    <div key={note.id}>
                        <div
                            className={`pointer-events-none absolute left-4 h-3 w-[44%] rounded transition ${chosen === note.id ? 'bg-amber-300/70' : 'bg-transparent'}`}
                            style={{ top: note.top }}
                        />
                        <button
                            type="button"
                            onClick={() => setChosen(chosen === note.id ? null : note.id)}
                            className={`absolute -right-6 w-36 rotate-3 rounded-sm bg-amber-200 p-2 text-left text-[11px] leading-snug text-amber-950 shadow-md transition hover:-translate-y-0.5 ${chosen === note.id ? 'ring-2 ring-amber-500' : ''}`}
                            style={{ top: `calc(${note.top} - 1.25rem)` }}
                        >
                            <span className="block font-semibold">
                                §{note.section} {note.title}
                            </span>
                            {note.note}
                        </button>
                    </div>
                ))}
            </div>
            <div className="text-sm">
                <p className="font-semibold">You don&apos;t write in a published book.</p>
                <p className="mt-1 text-stone-600">
                    Everyone has the same printing. Your Changes are notes stuck to a page: they say which section, and
                    what&apos;s different. Anyone can see exactly what you changed, and that everything else is as
                    published.
                </p>
                {chosen && (
                    <p className="mt-3 rounded-md bg-amber-50 px-3 py-2 text-amber-900 ring-1 ring-amber-200">
                        Stuck to Section {NOTES.find((note) => note.id === chosen)?.section}. The printed words stay
                        readable underneath.
                    </p>
                )}
            </div>
        </div>
    );
}

/* ---------- E. Software ---------- */

function Software() {
    return (
        <div className="grid gap-6 md:grid-cols-[minmax(0,1fr)_17rem]">
            <pre className="overflow-x-auto rounded-lg bg-stone-900 p-5 font-mono text-[13px] leading-6 text-stone-100">
                <span className="text-stone-400"># acme-cloud-service.agreement</span>
                {'\n'}
                <span className="text-sky-300">standard</span>
                {' = "commonpaper/cloud-service@<version>"   '}
                <span className="text-stone-400"># pinned by its hash (illustrative)</span>
                {'\n\n'}
                <span className="text-indigo-300">[cover]</span>
                {
                    '\nProvider        = "Northwind Analytics, Inc."\nCustomer        = "Acme Legal LLP"\nEffective Date  = 2027-01-01\nGoverning Law   = "Delaware"\n\n'
                }
                <span className="text-amber-300">[[changes]]</span>
                {'\nreplaces = "4.3"\ntext     = "Customer will pay invoices within 45 days."\n\n'}
                <span className="text-amber-300">[[changes]]</span>
                {'\nadds_to  = "8.1"\ntext     = "Data-breach claims are capped at 3× the General Cap Amount."'}
            </pre>
            <dl className="space-y-3 text-sm">
                <div>
                    <dt className="font-semibold text-sky-700">Dependency, pinned</dt>
                    <dd className="text-stone-600">
                        Like a library version: everyone on that version has identical text, proved by its hash.
                    </dd>
                </div>
                <div>
                    <dt className="font-semibold text-indigo-700">Configuration</dt>
                    <dd className="text-stone-600">The Cover Page: settings the standard expects you to provide.</dd>
                </div>
                <div>
                    <dt className="font-semibold text-amber-700">Patches</dt>
                    <dd className="text-stone-600">Small, named, reviewable. You never fork the library.</dd>
                </div>
            </dl>
        </div>
    );
}
