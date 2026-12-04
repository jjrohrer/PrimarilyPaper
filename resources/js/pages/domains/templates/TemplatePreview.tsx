import { Link } from '@inertiajs/react';

import { Card, ClauseText } from '../../../ui';
import type { Section } from '../../../ui';
import type { Template } from './Index';

export interface Preview {
    template: Template;
    sections: Section[];
}

/** (ai) A template read in full: where it comes from, the Cover Page you'd fill in, then its terms. */
export function TemplatePreview({ preview }: { preview: Preview }) {
    const { template, sections } = preview;
    const cover = sections.filter((section) => section.kind === 'field');
    const terms = sections.filter((section) => section.kind !== 'field');

    return (
        <>
            <p className="mb-4 max-w-2xl text-sm text-stone-600">
                {template.summary} Published by {template.publisher} at{' '}
                <a href={template.source_url} className="underline" target="_blank" rel="noreferrer">
                    {template.source_url.replace('https://', '')}
                </a>{' '}
                under{' '}
                <a href={template.license_url} className="underline" target="_blank" rel="noreferrer">
                    {template.license}
                </a>
                : free to use, with credit (the last paragraph gives it).{' '}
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
        </>
    );
}
