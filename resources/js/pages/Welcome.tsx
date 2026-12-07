import { Link, usePage } from '@inertiajs/react';

import { Card, CopyBox, HashFingerprint, LinkButton, Wordmark } from '../ui';
import type { Fingerprint, SharedProps } from '../ui';

interface Props {
    sample_clause: string;
    fingerprint: Fingerprint;
}

export default function Welcome({ sample_clause, fingerprint }: Props) {
    const { viewer } = usePage<SharedProps>().props;

    return (
        <div className="min-h-screen bg-stone-50 text-stone-900">
            <header className="mx-auto flex max-w-5xl items-center justify-between px-4 py-5 sm:px-6">
                <Wordmark />
                <nav className="flex items-center gap-4 text-sm">
                    {viewer ? (
                        <Link href="/agreements" className="font-medium underline">
                            Your agreements
                        </Link>
                    ) : (
                        <>
                            <Link href="/login" className="text-stone-600 hover:text-stone-900">
                                Sign in
                            </Link>
                            <LinkButton href="/register">Create an account</LinkButton>
                        </>
                    )}
                </nav>
            </header>

            <main className="mx-auto max-w-5xl px-4 pb-16 sm:px-6">
                <section className="py-12 sm:py-16">
                    <h1 className="max-w-2xl text-4xl font-semibold tracking-tight sm:text-5xl">
                        Contracts you can check yourself.
                    </h1>
                    <p className="mt-4 max-w-2xl text-lg text-stone-600">
                        Open standard terms, adopted word for word. A hash on every version that your own computer can
                        verify. Reviews from your own AI, on your own subscription.
                    </p>
                    {!viewer && (
                        <div className="mt-8 flex flex-wrap gap-3">
                            <LinkButton href="/register">Create an account</LinkButton>
                            <LinkButton href="/login" variant="secondary">
                                Sign in
                            </LinkButton>
                        </div>
                    )}
                </section>

                <section className="grid gap-4 md:grid-cols-3">
                    <Card title="Standard terms, unchanged">
                        <p className="text-sm text-stone-600">
                            The standard part of every agreement is an open-licensed standard, used exactly as
                            published. Your deal terms sit on a short cover page, so it is easy to see what differs.
                        </p>
                    </Card>
                    <Card title="Trust the printout, not us">
                        <p className="text-sm text-stone-600">
                            Every version gets a SHA-256 hash, drawn as a colour strip and a stamp you can compare at a
                            glance. Recompute it with tools already on your computer.
                        </p>
                    </Card>
                    <Card title="Your AI reviews it">
                        <p className="text-sm text-stone-600">
                            Claude Code, Codex and other tools connect over MCP to read an agreement and post a review,
                            clause by clause. Ask several and compare.
                        </p>
                    </Card>
                </section>

                <section className="mt-12">
                    <Card title="Try it: this clause has a fingerprint">
                        <blockquote className="border-l-2 border-stone-300 pl-3 text-stone-800">
                            {sample_clause}
                        </blockquote>
                        <div className="mt-4">
                            <HashFingerprint fingerprint={fingerprint} />
                        </div>
                        <p className="mt-4 text-sm text-stone-600">Check it on a Mac or Linux:</p>
                        <div className="mt-1">
                            <CopyBox text={`printf '%s\\n' "${sample_clause}" | shasum -a 256`} />
                        </div>
                    </Card>
                </section>
            </main>

            <footer className="border-t border-stone-200 py-6 text-center text-xs text-stone-500">
                Early prototype ·{' '}
                <a href="https://github.com/jjrohrer/PrimarilyPaper" className="underline">
                    Open source on GitHub
                </a>{' '}
                ·{' '}
                <a href="/verify" className="underline">
                    Check a copy
                </a>{' '}
                · Built with Laravel for Rust
            </footer>
        </div>
    );
}
