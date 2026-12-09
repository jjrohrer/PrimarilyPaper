import { router } from '@inertiajs/react';
import { useState } from 'react';

import { Badge, Button, Card, flash, Page, SlideOver } from '../../../ui';
import { ExplainerCarousel } from '../../../explainers/ExplainerCarousel';
import { StartDialog } from './StartDialog';
import { TemplatePreview, type Preview } from './TemplatePreview';

export interface Template {
    slug: string;
    title: string;
    summary: string;
    category: string;
    publisher: string;
    source_url: string;
    license: string;
    license_url: string;
    clauses: number;
    source_file: string;
    source_commit: string;
    standard_sha256: string;
}

/**
 * (ai) Where a new agreement starts: an open-source standard (free to use and change, with credit) or a blank page.
 * Starting copies the text into your team; the original stays untouched.
 */
export default function TemplatesIndex({ templates, preview }: { templates: Template[]; preview?: Preview | null }) {
    const [starting, setStarting] = useState<{ slug: string; title: string } | null>(null);
    // (ai) Previews open in a slide-over over the list, so closing it lands back on the same card, flashed.
    const [previewing, setPreviewing] = useState<Template | null>(null);
    const open = (template: Template) => {
        setPreviewing(template);
        router.reload({ only: ['preview'], data: { preview: template.slug } });
    };
    const close = () => {
        const slug = previewing?.slug;
        setPreviewing(null);
        if (slug) window.setTimeout(() => flash(`template-${slug}`), 50);
    };
    const loaded = previewing && preview?.template.slug === previewing.slug ? preview : null;
    const categories = [...new Set(templates.map((template) => template.category))];

    return (
        <Page eyebrow="New agreement" title="Start from a template">
            <p className="mb-6 max-w-2xl text-sm text-stone-600">
                Open-source standard agreements written by lawyers, free to use with credit to the publisher. Starting
                one makes your own copy: you fill in its Cover Page and add any Changes, while the standard wording
                stays as published. Then publish it and send it for signature.
            </p>

            <ExplainerCarousel />

            {/* (ai) JJ's call (2026-12-09): we point employers to well-known free forms rather than write employee
                terms ourselves. The Mutual NDA here is business to business. */}
            <section className="mb-8">
                <Card title="Hiring someone?">
                    <div className="space-y-2 text-sm text-stone-700">
                        <p>
                            The Mutual NDA below is for two businesses exploring a deal. It isn&apos;t an employee
                            agreement: it has no invention assignment (so work an employee creates isn&apos;t
                            automatically the company&apos;s) and no whistleblower notice under the US Defend Trade
                            Secrets Act.
                        </p>
                        <p>
                            For employees, start from a free, widely used form drafted by a law firm, and have a lawyer
                            check it for your state or country:
                        </p>
                        <ul className="list-disc space-y-1 pl-5">
                            <li>
                                <a
                                    href="https://www.cooleygo.com/documents/form-employee-confidential-information-inventions-assignment-agreement/"
                                    className="underline"
                                    target="_blank"
                                    rel="noreferrer"
                                >
                                    Employee Confidential Information and Inventions Assignment Agreement
                                </a>{' '}
                                <span className="text-stone-500">(Cooley GO)</span>
                            </li>
                            <li>
                                <a
                                    href="https://www.cooleygo.com/documents/form-employee-offer-letter/"
                                    className="underline"
                                    target="_blank"
                                    rel="noreferrer"
                                >
                                    Employee offer letter
                                </a>{' '}
                                <span className="text-stone-500">(Cooley GO)</span>
                            </li>
                        </ul>
                        <p className="text-stone-500">These are outside links; we don&apos;t host or change them.</p>
                    </div>
                </Card>
            </section>

            {categories.map((category) => (
                <section key={category} className="mb-8">
                    <h2 className="mb-3 text-sm font-semibold tracking-wide text-stone-500 uppercase">{category}</h2>
                    <div className="grid gap-4 md:grid-cols-2">
                        {templates
                            .filter((template) => template.category === category)
                            .map((template) => (
                                <div key={template.slug} id={`template-${template.slug}`} className="rounded-lg">
                                    <Card>
                                        <div className="flex h-full flex-col gap-3">
                                            <div>
                                                <h3 className="font-semibold">{template.title}</h3>
                                                <p className="mt-1 text-sm text-stone-600">{template.summary}</p>
                                            </div>
                                            <p className="flex flex-wrap items-center gap-2 text-xs text-stone-500">
                                                <span>{template.publisher}</span>
                                                <Badge>{template.license}</Badge>
                                                <span>{template.clauses} clauses</span>
                                            </p>
                                            <p
                                                className="font-mono text-[11px] break-all text-stone-400"
                                                title={`Converted from ${template.source_url}/blob/${template.source_commit}/${template.source_file}`}
                                            >
                                                Standard Terms sha256 {template.standard_sha256}
                                            </p>
                                            <div className="mt-auto flex gap-2">
                                                <Button
                                                    onClick={() =>
                                                        setStarting({ slug: template.slug, title: template.title })
                                                    }
                                                >
                                                    Use this template
                                                </Button>
                                                <Button variant="secondary" onClick={() => open(template)}>
                                                    Preview
                                                </Button>
                                            </div>
                                        </div>
                                    </Card>
                                </div>
                            ))}
                    </div>
                </section>
            ))}

            <section className="mb-8">
                <h2 className="mb-3 text-sm font-semibold tracking-wide text-stone-500 uppercase">Or</h2>
                <Card muted>
                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h3 className="font-semibold">Blank agreement</h3>
                            <p className="mt-1 text-sm text-stone-600">Start from an empty page and write your own.</p>
                        </div>
                        <Button variant="secondary" onClick={() => setStarting({ slug: 'blank', title: '' })}>
                            Start blank
                        </Button>
                    </div>
                </Card>
            </section>

            <SlideOver
                open={previewing !== null}
                onClose={close}
                eyebrow={previewing ? `Template preview · ${previewing.publisher}` : undefined}
                title={previewing?.title ?? ''}
                actions={
                    previewing && (
                        <Button
                            onClick={() => {
                                const chosen = previewing;
                                setPreviewing(null);
                                setStarting({ slug: chosen.slug, title: chosen.title });
                            }}
                        >
                            Use this template
                        </Button>
                    )
                }
            >
                {loaded ? <TemplatePreview preview={loaded} /> : <p className="text-sm text-stone-500">Loading…</p>}
            </SlideOver>

            <StartDialog
                slug={starting?.slug ?? 'blank'}
                title={starting?.title ?? ''}
                open={starting !== null}
                onClose={() => setStarting(null)}
            />
        </Page>
    );
}
