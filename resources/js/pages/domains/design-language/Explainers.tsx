import { Link } from '@inertiajs/react';

import { ExplainerCarousel } from '../../../explainers/ExplainerCarousel';
import { CONCEPTS } from '../../../explainers/concepts';
import { Page } from '../../../ui';

/**
 * (ai) The explainers for agreements on standard terms: first as people meet them (the carousel, one picture at a
 * time), then all five laid out for comparing and tweaking.
 */
export default function Explainers() {
    return (
        <Page eyebrow="Admin · Design language · Explainers" title="How do we explain standard terms?">
            <p className="mb-6 max-w-3xl text-ink-2">
                One idea, five pictures: <strong>you don&apos;t edit the standard contract</strong>; you fill in a Cover
                Page and list your Changes. People switch to whichever picture clicks for them. It&apos;s also on the{' '}
                <Link href="/admin/ui/agreement" className="underline">
                    agreement page mockup
                </Link>
                .
            </p>

            <h2 className="mb-3 text-sm font-semibold tracking-wide text-ink-3 uppercase">As people see it</h2>
            <ExplainerCarousel collapsible={false} />

            <h2 className="mt-12 mb-3 text-sm font-semibold tracking-wide text-ink-3 uppercase">
                All five, for comparing
            </h2>
            <div className="space-y-10">
                {CONCEPTS.map((concept, index) => (
                    <section
                        key={concept.key}
                        aria-labelledby={`concept-${concept.key}`}
                        className="rounded-lg border border-line-soft bg-surface"
                    >
                        <header className="border-b border-line-soft px-6 py-4">
                            <h3 id={`concept-${concept.key}`} className="text-lg font-semibold">
                                <span className="mr-2 inline-flex size-7 items-center justify-center rounded-full bg-action text-sm text-on-action">
                                    {String.fromCharCode(65 + index)}
                                </span>
                                {concept.label}: {concept.title}
                            </h3>
                            <p className="mt-1 text-sm text-ink-2">{concept.caption}</p>
                            <p className="mt-1 text-xs text-ink-3">On its own, best for: {concept.bestFor}</p>
                        </header>
                        <div className="overflow-hidden px-6 py-8">
                            <concept.Picture />
                        </div>
                    </section>
                ))}
            </div>
        </Page>
    );
}
