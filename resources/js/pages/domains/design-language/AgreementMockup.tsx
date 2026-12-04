import { useState, type ReactNode } from 'react';

import { Badge, Button, Card, LinkButton, ClauseText, flash, jumpTo, Page, SlideOver } from '../../../ui';
import type { Section } from '../../../ui';
import type { Preview } from '../templates/TemplatePreview';

type ChangeKind = 'replaces' | 'adds to' | 'removes';

interface Change {
    id: string;
    kind: ChangeKind;
    target: string;
    text: string;
}

// (ai) Sample values for the mockup: a deal half filled in.
const SAMPLE: Record<string, string> = {
    Provider: 'Northwind Analytics, Inc.',
    Customer: 'Acme Legal LLP',
    'Effective Date': 'January 1, 2027',
    'Order Date': 'December 15, 2026',
    'Subscription Period': '12 months',
    'Technical Support': 'Email, business days, 9am–5pm ET',
    'General Cap Amount': 'Fees paid in the 12 months before the claim',
    'Governing Law': 'Delaware',
    'Chosen Courts': 'State or federal courts in Wilmington, Delaware',
};

const CHANGES: Change[] = [
    {
        id: 'c1',
        kind: 'replaces',
        target: 's4-3',
        text: 'Customer will pay invoices within 45 days of receipt (instead of 30).',
    },
    {
        id: 'c2',
        kind: 'adds to',
        target: 's8-1',
        text: 'The cap does not apply to Provider’s breach of its data security obligations, which are capped at 3× the General Cap Amount.',
    },
];

const kindTone: Record<ChangeKind, 'info' | 'neutral'> = { replaces: 'info', 'adds to': 'neutral', removes: 'neutral' };

/**
 * (ai) Mockup: how an agreement built on open standard terms could look. The contract is three things, read in this
 * order of authority: Changes, then the Cover Page, then the Standard Terms, which are used exactly as published and
 * never edited, so the other side only has to read the first two. Nothing here saves.
 */
export default function AgreementMockup({ preview }: { preview: Preview }) {
    const { template, sections } = preview;
    const fields = sections.filter((section) => section.kind === 'field');
    const terms = sections.filter((section) => section.kind !== 'field');
    const [values, setValues] = useState<Record<string, string>>(SAMPLE);
    const [explained, setExplained] = useState(true);
    const [reading, setReading] = useState<{ at?: string; from: string } | null>(null);
    const filled = fields.filter((field) => values[field.heading ?? '']?.trim()).length;
    const byId = new Map(terms.map((section) => [section.id, section]));
    const name = (id: string) => {
        const section = byId.get(id);
        return section ? `${section.reference} ${section.heading ?? ''}`.trim() : id;
    };

    const openTerms = (from: string, at?: string) => {
        setReading({ from, at });
        if (at) window.setTimeout(() => jumpTo(at), 350);
    };
    const closeTerms = () => {
        const from = reading?.from;
        setReading(null);
        if (from) window.setTimeout(() => flash(from), 50);
    };

    return (
        <Page
            eyebrow="Admin · Design language · Mockup · Agreement on standard terms"
            title="Acme – Cloud Service Agreement"
            aside={
                <div className="flex gap-2">
                    <LinkButton variant="secondary" href="/admin/ui/explainers">
                        Explainer concepts
                    </LinkButton>
                    <Button variant="secondary" onClick={() => setExplained(true)}>
                        How this works
                    </Button>
                    <Button disabled>Publish 1.0</Button>
                </div>
            }
        >
            <p className="mb-6 rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-900 ring-1 ring-amber-300">
                Mockup: nothing is saved. It shows an agreement started from the {template.publisher} {template.title}{' '}
                under the rule that standard terms are used as published and never edited.
            </p>

            {explained && <HowItWorks onClose={() => setExplained(false)} />}

            <div className="grid gap-8 lg:grid-cols-[minmax(0,1fr)_16rem]">
                <div className="space-y-8">
                    {/* 1. Cover Page */}
                    <section id="part-cover" aria-labelledby="cover-title" className="rounded-lg">
                        <PartHeading
                            number={1}
                            id="cover-title"
                            title="Cover Page"
                            note="Your deal: who, when, how much. The terms refer to these by name."
                            status={
                                <span className={filled < fields.length ? 'text-amber-700' : 'text-emerald-700'}>
                                    {filled} of {fields.length} filled in
                                </span>
                            }
                        />
                        <Card>
                            <dl className="divide-y divide-stone-100">
                                {fields.map((field) => {
                                    const key = field.heading ?? field.id;
                                    return (
                                        <div
                                            key={field.id}
                                            className="grid gap-1 py-2 sm:grid-cols-[13rem_minmax(0,1fr)] sm:gap-4"
                                        >
                                            <dt className="pt-2 text-sm font-medium text-stone-700">
                                                <label htmlFor={`mock-${field.id}`}>{key}</label>
                                            </dt>
                                            <dd>
                                                <textarea
                                                    id={`mock-${field.id}`}
                                                    rows={1}
                                                    value={values[key] ?? ''}
                                                    placeholder="Not filled in yet"
                                                    onChange={(event) =>
                                                        setValues({ ...values, [key]: event.target.value })
                                                    }
                                                    className="block min-h-10 w-full resize-y rounded-md border border-stone-300 px-3 py-2 text-base [field-sizing:content] placeholder:text-amber-700/70 focus:border-stone-500 focus:ring-2 focus:ring-stone-200 focus:outline-none"
                                                />
                                            </dd>
                                        </div>
                                    );
                                })}
                            </dl>
                        </Card>
                    </section>

                    {/* 2. Standard Terms */}
                    <section id="part-terms" aria-labelledby="terms-title" className="rounded-lg">
                        <PartHeading
                            number={2}
                            id="terms-title"
                            title="Standard Terms"
                            note="Used exactly as published, so both sides already know them."
                            status={<span className="text-emerald-700">✓ Unchanged</span>}
                        />
                        <Card>
                            <div className="flex flex-wrap items-start justify-between gap-4">
                                <div className="min-w-0">
                                    <p className="font-semibold">
                                        {template.publisher} {template.title}
                                    </p>
                                    <p className="mt-1 text-sm text-stone-600">
                                        {terms.filter((section) => section.kind === 'clause').length} sections ·{' '}
                                        <a
                                            href={template.source_url}
                                            className="underline"
                                            target="_blank"
                                            rel="noreferrer"
                                        >
                                            published source
                                        </a>{' '}
                                        · {template.license}
                                    </p>
                                    <p className="mt-3 flex items-center gap-2 text-sm text-stone-700">
                                        <LockIcon />
                                        Not edited here. Anything you want different goes in Changes below.
                                    </p>
                                </div>
                                <Button variant="secondary" onClick={() => openTerms('part-terms')}>
                                    Read the terms
                                </Button>
                            </div>
                        </Card>
                    </section>

                    {/* 3. Changes */}
                    <section id="part-changes" aria-labelledby="changes-title" className="rounded-lg">
                        <PartHeading
                            number={3}
                            id="changes-title"
                            title="Changes"
                            note="What this deal does differently. Each one names the section it changes, and wins over it."
                            status={<span className="text-stone-500">{CHANGES.length} changes</span>}
                        />
                        <div className="space-y-3">
                            {CHANGES.map((change, index) => (
                                <div key={change.id} id={`change-${change.id}`} className="rounded-lg">
                                    <Card>
                                        <div className="flex flex-wrap items-center gap-2 text-sm">
                                            <span className="font-semibold tabular-nums">Change {index + 1}</span>
                                            <Badge tone={kindTone[change.kind]}>{change.kind}</Badge>
                                            <button
                                                type="button"
                                                onClick={() => openTerms(`change-${change.id}`, change.target)}
                                                className="font-medium text-indigo-700 underline hover:text-indigo-900"
                                            >
                                                {name(change.target)}
                                            </button>
                                        </div>
                                        <p className="mt-2 leading-relaxed">{change.text}</p>
                                    </Card>
                                </div>
                            ))}
                            <button
                                type="button"
                                className="w-full rounded-lg border border-dashed border-stone-300 px-4 py-3 text-sm text-stone-600 hover:border-stone-400 hover:bg-white hover:text-stone-900"
                            >
                                + Add a change: pick a section of the Standard Terms, then say what&apos;s different
                            </button>
                        </div>
                    </section>
                </div>

                <aside className="lg:sticky lg:top-6 lg:self-start">
                    <Card title="If they disagree">
                        <ol className="space-y-2 text-sm">
                            <li>
                                <span className="font-semibold">1. Changes</span> win over everything else,
                            </li>
                            <li>
                                <span className="font-semibold">2. then the Cover Page,</span>
                            </li>
                            <li>
                                <span className="font-semibold">3. then the Standard Terms.</span>
                            </li>
                        </ol>
                        <p className="mt-3 text-xs text-stone-500">
                            So the other side reads parts 1 and 3, checks that part 2 is the unchanged standard, and is
                            done.
                        </p>
                    </Card>
                </aside>
            </div>

            <SlideOver
                open={reading !== null}
                onClose={closeTerms}
                eyebrow={`Standard Terms · ${template.publisher} · read only`}
                title={template.title}
            >
                <p className="mb-4 flex items-center gap-2 rounded-md bg-stone-100 px-3 py-2 text-sm text-stone-700">
                    <LockIcon />
                    Exactly as published. To change a section, close this and add a Change.
                </p>
                <div className="space-y-3">
                    {terms.map((section: Section) => (
                        <div key={section.id} style={{ marginLeft: `${Math.max(0, section.depth - 1) * 1.5}rem` }}>
                            <ClauseText section={section} />
                            {CHANGES.filter((change) => change.target === section.id).map((change) => (
                                <p
                                    key={change.id}
                                    className="mt-1 rounded-md bg-indigo-50 px-3 py-1.5 text-sm text-indigo-900 ring-1 ring-indigo-200"
                                >
                                    Changed by this agreement ({change.kind}): {change.text}
                                </p>
                            ))}
                        </div>
                    ))}
                </div>
            </SlideOver>
        </Page>
    );
}

function HowItWorks({ onClose }: { onClose: () => void }) {
    const parts = [
        {
            title: 'Cover Page',
            body: 'The details of your deal: the parties, dates, fees, Governing Law. You fill these in.',
        },
        {
            title: 'Standard Terms',
            body: 'A published, lawyer-written agreement (here Common Paper’s), used word for word. Nobody edits it, so nobody has to re-read it.',
        },
        {
            title: 'Changes',
            body: 'Anything this deal does differently, listed on its own and pointing at the section it changes. Changes win.',
        },
    ];

    return (
        <section
            aria-labelledby="how-title"
            className="mb-8 rounded-lg border border-indigo-200 bg-indigo-50/60 p-5 text-sm text-stone-700"
        >
            <div className="mb-4 flex items-start justify-between gap-4">
                <div>
                    <h2 id="how-title" className="text-base font-semibold text-stone-900">
                        How an agreement on standard terms works
                    </h2>
                    <p className="mt-1 max-w-2xl">
                        Instead of marking up a long contract, both sides start from the same public terms and only
                        write down what&apos;s specific to them. Reviewing takes minutes, because the only new words are
                        on the Cover Page and in the Changes.
                    </p>
                </div>
                <button
                    type="button"
                    aria-label="Hide this explanation"
                    onClick={onClose}
                    className="rounded px-1 text-stone-500 hover:bg-white hover:text-stone-900"
                >
                    ✕
                </button>
            </div>
            <ol className="grid gap-3 md:grid-cols-3">
                {parts.map((part, index) => (
                    <li key={part.title} className="rounded-md bg-white p-4 ring-1 ring-indigo-100">
                        <p className="mb-1 font-semibold text-stone-900">
                            <span className="mr-2 inline-flex size-6 items-center justify-center rounded-full bg-indigo-600 text-xs text-white">
                                {index + 1}
                            </span>
                            {part.title}
                        </p>
                        <p>{part.body}</p>
                    </li>
                ))}
            </ol>
        </section>
    );
}

function PartHeading({
    number,
    id,
    title,
    note,
    status,
}: {
    number: number;
    id: string;
    title: string;
    note: string;
    status: ReactNode;
}) {
    return (
        <div className="mb-3 flex flex-wrap items-end justify-between gap-2">
            <div>
                <h2 id={id} className="flex items-center gap-2 text-lg font-semibold">
                    <span className="inline-flex size-7 items-center justify-center rounded-full bg-stone-900 text-sm text-white">
                        {number}
                    </span>
                    {title}
                </h2>
                <p className="mt-1 text-sm text-stone-600">{note}</p>
            </div>
            <p className="text-sm font-medium">{status}</p>
        </div>
    );
}

function LockIcon() {
    return (
        <svg
            aria-hidden
            viewBox="0 0 20 20"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.6"
            className="size-4 shrink-0"
        >
            <rect x="4" y="9" width="12" height="8" rx="1.5" />
            <path d="M7 9V6.5a3 3 0 0 1 6 0V9" />
        </svg>
    );
}
