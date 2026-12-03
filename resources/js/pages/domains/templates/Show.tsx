import { Link } from '@inertiajs/react';
import { useState } from 'react';

import { Button, Card, ClauseText, Page } from '../../../ui';
import type { Section } from '../../../ui';
import type { Template } from './Index';
import { StartDialog } from './StartDialog';

/** (ai) A template read in full before using it, with its source and licence. */
export default function TemplateShow({ preview }: { preview: { template: Template; sections: Section[] } }) {
    const { template, sections } = preview;
    const [starting, setStarting] = useState(false);
    const cover = sections.filter((section) => section.kind === 'field');
    const terms = sections.filter((section) => section.kind !== 'field');

    return (
        <Page
            eyebrow={`Template · ${template.publisher}`}
            title={template.title}
            aside={<Button onClick={() => setStarting(true)}>Use this template</Button>}
        >
            <p className="mb-4 max-w-2xl text-sm text-stone-600">
                {template.summary} Published by {template.publisher} at{' '}
                <a href={template.source_url} className="underline" target="_blank" rel="noreferrer">
                    {template.source_url.replace('https://', '')}
                </a>{' '}
                under{' '}
                <a href={template.license_url} className="underline" target="_blank" rel="noreferrer">
                    {template.license}
                </a>
                : free to use and change, with credit (the last paragraph gives it).{' '}
                <Link href="/templates" className="underline">
                    All templates
                </Link>
            </p>
            {cover.length > 0 && (
                <div className="mb-6">
                    <Card title="Cover Page">
                        <p className="mb-3 text-sm text-stone-600">
                            You fill these in on your copy; the terms below refer to them by name.
                        </p>
                        <ul className="grid gap-x-6 gap-y-1 text-sm sm:grid-cols-2">
                            {cover.map((field) => (
                                <li key={field.id}>
                                    <span className="font-medium">{field.heading}</span>
                                    {field.text && <span className="text-stone-500"> — {field.text}</span>}
                                </li>
                            ))}
                        </ul>
                    </Card>
                </div>
            )}
            <Card>
                <div className="space-y-3">
                    {terms.map((section) => (
                        <div key={section.id} style={{ marginLeft: `${Math.max(0, section.depth - 1) * 1.5}rem` }}>
                            <ClauseText section={section} />
                        </div>
                    ))}
                </div>
            </Card>
            <StartDialog
                slug={template.slug}
                title={template.title}
                open={starting}
                onClose={() => setStarting(false)}
            />
        </Page>
    );
}
