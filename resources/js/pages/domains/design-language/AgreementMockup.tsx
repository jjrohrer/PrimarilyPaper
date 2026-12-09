import { useState, type ReactNode } from 'react';

import { ExplainerCarousel } from '../../../explainers/ExplainerCarousel';
import {
    AddButton,
    Badge,
    Button,
    Card,
    ClauseText,
    flash,
    jumpTo,
    LinkButton,
    Page,
    SlideOver,
    TextArea,
    TextButton,
} from '../../../ui';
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
                    <Button disabled>Publish 1.0</Button>
                </div>
            }
        >
            <p className="mb-6 rounded-md bg-warning-soft px-3 py-2 text-sm text-warning-ink ring-1 ring-warning-line">
                Mockup: nothing is saved. It shows an agreement started from the {template.publisher} {template.title}{' '}
                under the rule that standard terms are used as published and never edited.
            </p>

            <ExplainerCarousel />

            <div className="grid gap-8 lg:grid-cols-[minmax(0,1fr)_16rem]">
                <div className="space-y-8">
                    {/* 1. Cover Page */}
                    <section id="part-cover" aria-labelledby="cover-title" className="rounded-lg">
                        <PartHeading
                            number={1}
                            id="cover-title"
                            title="Cover Page"
                            note="Deal details referenced by the Standard Terms."
                            status={
                                <span className={filled < fields.length ? 'text-warning-ink' : 'text-success-ink'}>
                                    {filled} of {fields.length} filled in
                                </span>
                            }
                        />
                        <Card>
                            <dl className="divide-y divide-line-soft">
                                {fields.map((field) => {
                                    const key = field.heading ?? field.id;
                                    return (
                                        <div
                                            key={field.id}
                                            className="grid gap-1 py-2 sm:grid-cols-[13rem_minmax(0,1fr)] sm:gap-4"
                                        >
                                            <dt className="pt-2 text-sm font-medium text-ink-2">{key}</dt>
                                            <dd>
                                                <TextArea
                                                    id={`mock-${field.id}`}
                                                    label={key}
                                                    labelHidden
                                                    autoGrow
                                                    rows={1}
                                                    value={values[key] ?? ''}
                                                    placeholder="Not filled in yet"
                                                    onChange={(event) =>
                                                        setValues({ ...values, [key]: event.target.value })
                                                    }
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
                            note="Used exactly as published."
                            status={<span className="text-success-ink">✓ Unchanged</span>}
                        />
                        <Card>
                            <div className="flex flex-wrap items-start justify-between gap-4">
                                <div className="min-w-0">
                                    <p className="font-semibold">
                                        {template.publisher} {template.title}
                                    </p>
                                    <p className="mt-1 text-sm text-ink-2">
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
                                    <p className="mt-3 flex items-center gap-2 text-sm text-ink-2">
                                        <LockIcon />
                                        Not editable. Record deviations under Changes.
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
                            note="Amendments to the Standard Terms. Each takes precedence over the section it references."
                            status={<span className="text-ink-3">{CHANGES.length} changes</span>}
                        />
                        <div className="space-y-3">
                            {CHANGES.map((change, index) => (
                                <div key={change.id} id={`change-${change.id}`} className="rounded-lg">
                                    <Card>
                                        <div className="flex flex-wrap items-center gap-2 text-sm">
                                            <span className="font-semibold tabular-nums">Change {index + 1}</span>
                                            <Badge tone={kindTone[change.kind]}>{change.kind}</Badge>
                                            <TextButton
                                                onClick={() => openTerms(`change-${change.id}`, change.target)}
                                                className="font-medium text-accent"
                                            >
                                                {name(change.target)}
                                            </TextButton>
                                        </div>
                                        <p className="mt-2 leading-relaxed">{change.text}</p>
                                    </Card>
                                </div>
                            ))}
                            <AddButton>Add change</AddButton>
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
                        <p className="mt-3 text-xs text-ink-3">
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
                <p className="mb-4 flex items-center gap-2 rounded-md bg-surface-muted px-3 py-2 text-sm text-ink-2">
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
                                    className="mt-1 rounded-md bg-accent-soft px-3 py-1.5 text-sm text-accent-strong ring-1 ring-accent-line"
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
                    <span className="inline-flex size-7 items-center justify-center rounded-full bg-action text-sm text-on-action">
                        {number}
                    </span>
                    {title}
                </h2>
                <p className="mt-1 text-sm text-ink-2">{note}</p>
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
