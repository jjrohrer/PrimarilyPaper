import { Link } from '@inertiajs/react';
import { useState } from 'react';

import { Badge, Button, Card, Page } from '../../../ui';
import { StartDialog } from './StartDialog';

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
export default function TemplatesIndex({ templates }: { templates: Template[] }) {
    const [starting, setStarting] = useState<{ slug: string; title: string } | null>(null);
    const categories = [...new Set(templates.map((template) => template.category))];

    return (
        <Page eyebrow="New agreement" title="Start from a template">
            <p className="mb-6 max-w-2xl text-sm text-stone-600">
                Open-source standard agreements, written by lawyers and free to use and change, with credit to the
                publisher. Starting one makes your own copy in your current team; edit it, review it with AI, and
                publish when it&apos;s ready.
            </p>

            {categories.map((category) => (
                <section key={category} className="mb-8">
                    <h2 className="mb-3 text-sm font-semibold tracking-wide text-stone-500 uppercase">{category}</h2>
                    <div className="grid gap-4 md:grid-cols-2">
                        {templates
                            .filter((template) => template.category === category)
                            .map((template) => (
                                <Card key={template.slug}>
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
                                            <Link
                                                href={`/templates/${template.slug}`}
                                                className="inline-flex items-center rounded-md px-3 py-1.5 text-sm font-medium text-stone-700 underline hover:bg-stone-100"
                                            >
                                                Preview
                                            </Link>
                                        </div>
                                    </div>
                                </Card>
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

            <StartDialog
                slug={starting?.slug ?? 'blank'}
                title={starting?.title ?? ''}
                open={starting !== null}
                onClose={() => setStarting(null)}
            />
        </Page>
    );
}
