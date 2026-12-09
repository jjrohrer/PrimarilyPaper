import { Link, usePage } from '@inertiajs/react';

import { Card, CheckCopyLink, CopyBox, HashFingerprint, LinkButton, Wordmark } from '../ui';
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
                        An NDA signed in five minutes, and you can prove what was signed.
                    </h1>
                    <p className="mt-4 max-w-2xl text-lg text-stone-600">
                        Start from a lawyer-written standard agreement, fill in the names and details, and send it for
                        signature. Everyone gets the same signed copy, and anyone can check later that it hasn&apos;t
                        been changed.
                    </p>
                    {!viewer && (
                        <div className="mt-8 flex flex-wrap gap-3">
                            <LinkButton href="/register">Create an account</LinkButton>
                            <LinkButton href="/login" variant="secondary">
                                Sign in
                            </LinkButton>
                        </div>
                    )}
                    <div className="mt-6">
                        <CheckCopyLink />
                    </div>
                </section>

                <section className="grid gap-4 md:grid-cols-3">
                    <Card title="Standard terms, unchanged">
                        <p className="text-sm text-stone-600">
                            The main wording is an open standard agreement, used exactly as published. Your deal sits on
                            a short Cover Page, so it&apos;s easy to see what&apos;s different about yours.
                        </p>
                    </Card>
                    <Card title="Proof you can check">
                        <p className="text-sm text-stone-600">
                            Every version gets a fingerprint printed on every page. Anyone can check a copy against it,
                            on our site or with tools already on their own computer, without trusting us.
                        </p>
                    </Card>
                    <Card title="Your AI can review it">
                        <p className="text-sm text-stone-600">
                            Connect the AI assistant you already use (Claude, Codex and others) to read an agreement and
                            suggest changes, clause by clause. Nothing changes until you accept.
                        </p>
                    </Card>
                </section>

                <section className="mt-12">
                    <Card title="For the curious: this clause has a fingerprint">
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
                    Open source on GitHub (code name PrimarilyPaper)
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
