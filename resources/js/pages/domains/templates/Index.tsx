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
