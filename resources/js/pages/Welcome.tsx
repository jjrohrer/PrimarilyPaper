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
                        Sign standard agreements. Prove what was signed.
                    </h1>
                    <p className="mt-4 max-w-2xl text-lg text-stone-600">
                        Start from a lawyer-written standard agreement, complete the Cover Page and send it for
                        signature. Every party receives the same signed copy, and any copy can be verified later.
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
                            The standard terms are used exactly as published. Deal-specific terms go on a one-page Cover
                            Page, so differences from the standard are easy to review.
                        </p>
                    </Card>
                    <Card title="Verifiable copies">
                        <p className="text-sm text-stone-600">
                            Every version carries a fingerprint on each page. Copies can be verified on this site or
                            independently with standard tools.
                        </p>
                    </Card>
                    <Card title="AI review">
                        <p className="text-sm text-stone-600">
                            Connect Claude, Codex or another assistant to review agreements and propose edits for your
                            approval.
                        </p>
                    </Card>
                </section>

                <section className="mt-12">
                    <h2 className="text-lg font-semibold">How verification works</h2>
                    <p className="mt-1 max-w-2xl text-sm text-stone-600">
                        Each agreement&apos;s text is reduced to a SHA-256 fingerprint, printed on every page. Changing
                        a single character changes the fingerprint.
                    </p>
                    <details className="mt-4">
                        <summary className="text-sm font-medium">Example</summary>
                        <div className="mt-3">
                            <Card title="Sample clause">
                                <blockquote className="border-l-2 border-stone-300 pl-3 text-stone-800">
                                    {sample_clause}
                                </blockquote>
                                <div className="mt-4">
                                    <HashFingerprint fingerprint={fingerprint} />
                                </div>
                                <p className="mt-4 text-sm text-stone-600">To reproduce it on macOS or Linux:</p>
                                <div className="mt-1">
                                    <CopyBox text={`printf '%s\\n' "${sample_clause}" | shasum -a 256`} />
                                </div>
                            </Card>
                        </div>
                    </details>
                </section>
            </main>

            <footer className="border-t border-stone-200 py-6 text-center text-xs text-stone-500">
                © 2026 PrincipallyPaper · Prototype ·{' '}
                <a href="/verify" className="underline">
                    Verify a copy
                </a>{' '}
                ·{' '}
                <a href="https://github.com/jjrohrer/PrimarilyPaper" className="underline">
                    Source code
                </a>
            </footer>
        </div>
    );
}
