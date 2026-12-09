import { Form, Link, router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { Button, Card, ClauseText, Page, TextArea, TextField } from '../../../ui';
import { Decisions, type Decision } from '../../../counterparty/Decisions';
import { StandardBadge, type StandardCheck } from '../../../verification/StandardBadge';
import { NetChanges, type NetChange } from '../../../versions/NetChanges';
import type { Fingerprint, Section } from '../../../ui';
import { SignatureBlock, type SignedFiles } from '../../../signing/SignatureBlock';
import { when, type Signer } from '../../../signing/SignerList';

interface Props {
    signing: {
        /** (ai) A newer published version than this request's: the page says so and signing asks first. */
        superseded_by: string | null;
        /** (ai) Where Sign and Decline post: the emailed link's address, or the signer's page in the app. */
        action: string;
        title: string;
        version: string;
        sent_by: string;
        sent_by_me: boolean;
        standard_check: StandardCheck | null;
        /** (ai) They reviewed an earlier version: what changed since, and what became of their proposals. */
        since_review: { since: string; changes: NetChange[]; decisions: Decision[]; review_url: string } | null;
        state: 'open' | 'completed' | 'declined' | 'cancelled';
        me: Signer;
        signers: Signer[];
        sections: Section[];
        fingerprint: Fingerprint;
        files: SignedFiles | null;
    };
}

/**
 * (ai) What a signer sees behind their emailed link: the exact published version, in the order it is hashed, with
 * its fingerprint; then the signature block (who signs, and who has); then their signature (typed name and consent)
 * or a way to decline.
 */
export default function Sign({ signing }: Props) {
    const { action, title, version, sent_by, sent_by_me, state, me, signers, sections, fingerprint, files } = signing;
    const canSign = state === 'open' && me.state !== 'signed' && me.state !== 'declined';

    return (
        <Page
            eyebrow={
                sent_by_me
                    ? `Your copy to sign · version ${version}`
                    : `${sent_by} asks you to sign · version ${version}`
            }
            title={title}
        >
            {!canSign && <Outcome state={state} me={me} />}
            {signing.standard_check && (
                <div className="mb-4">
                    <StandardBadge check={signing.standard_check} />
                </div>
            )}

            {signing.superseded_by && signing.state === 'open' && (
                <p className="mb-4 rounded-md bg-amber-50 px-4 py-3 text-sm text-amber-950 ring-1 ring-amber-300">
                    <span className="font-semibold">Version {signing.superseded_by} has been published.</span> This
                    request is for version {version}, shown below, which does not include changes made since. Ask{' '}
                    {sent_by} to send version {signing.superseded_by} if that is the one you mean to sign.
                </p>
            )}
            {signing.since_review && (
                <div className="mb-6">
                    <Card title={`Since you reviewed version ${signing.since_review.since}`}>
                        <div className="space-y-4 text-sm">
                            {signing.since_review.changes.length > 0 && (
                                <div>
                                    <p className="mb-2 font-medium">What changed in version {version}</p>
                                    <NetChanges changes={signing.since_review.changes} />
                                </div>
                            )}
                            {signing.since_review.decisions.length > 0 && (
                                <div>
                                    <p className="mb-2 font-medium">What {sent_by} decided about your proposals</p>
                                    <Decisions decisions={signing.since_review.decisions} />
                                </div>
                            )}
                            <p className="text-stone-600">
                                Signing means agreeing to version {version} as it stands below. If something&apos;s
                                still wrong, don&apos;t sign: say so from{' '}
                                <a href={signing.since_review.review_url} className="underline">
                                    your review
                                </a>{' '}
                                instead.
                            </p>
                        </div>
                    </Card>
                </div>
            )}
            {canSign && (
                <p className="mb-3 text-sm text-stone-600">
                    Read the agreement below; you sign at the end.{' '}
                    <a href="#sign-here" className="underline">
                        Go to signing ↓
                    </a>
                </p>
            )}
            <article className="space-y-3 rounded-lg border border-stone-200 bg-white p-6 leading-relaxed [overflow-wrap:anywhere] sm:p-8">
                {sections.map((section) => (
                    <div key={section.id} style={{ marginLeft: `${Math.max(0, section.depth - 1) * 1.5}rem` }}>
                        <ClauseText section={section} />
                    </div>
                ))}
            </article>

            <SignatureBlock
                signers={signers}
                fingerprint={fingerprint}
                files={files}
                agreement={title}
                version={version}
            />
            <p className="mt-3 text-sm">
                <Link href={`${action}/printout`} className="underline">
                    Printout and PDF
                </Link>
            </p>

            {canSign && (
                <div id="sign-here" className="scroll-mt-4">
                    <SignatureForm action={action} me={me} version={version} newer={signing.superseded_by} />
                </div>
            )}
            {canSign && <ReadingBar />}
            {canSign && <div aria-hidden className="h-14" />}
        </Page>
    );
}

function Outcome({ state, me }: { state: Props['signing']['state']; me: Signer }) {
    const text =
        me.state === 'signed' && me.signed_at
            ? `You signed as “${me.signed_name}” on ${when(me.signed_at)}.${state === 'completed' ? ' All parties have signed; the signed copy was emailed to you.' : ' You will receive the signed copy by email once all parties have signed.'}`
            : me.state === 'declined'
              ? 'You declined to sign. The sender has been told.'
              : state === 'cancelled'
                ? 'The sender withdrew this request, so it can no longer be signed.'
                : state === 'declined'
                  ? 'Someone declined to sign, so this request is closed.'
                  : 'Everyone has signed.';
    const good = me.state === 'signed';

    return (
        <p
            className={`mb-6 rounded-md px-4 py-3 text-sm ring-1 ${good ? 'bg-emerald-50 text-emerald-900 ring-emerald-200' : 'bg-stone-100 text-stone-700 ring-stone-200'}`}
        >
            {text}
        </p>
    );
}

function SignatureForm({
    action,
    me,
    version,
    newer,
}: {
    action: string;
    me: Signer;
    version: string;
    newer: string | null;
}) {
    const [declining, setDeclining] = useState(false);

    return (
        <div className="mt-8">
            <Card title={`Sign for ${me.party}${me.organization ? ` (${me.organization})` : ''}`}>
                {declining ? (
                    <Form action={`${action}/decline`} method="post" className="space-y-3">
                        {({ errors, processing }) => (
                            <>
                                <TextArea
                                    label="Reason for declining (optional)"
                                    name="reason"
                                    rows={3}
                                    error={errors.reason}
                                />
                                <div className="flex flex-wrap justify-end gap-2">
                                    <Button type="button" variant="secondary" onClick={() => setDeclining(false)}>
                                        Back
                                    </Button>
                                    <Button type="submit" variant="danger" disabled={processing}>
                                        Decline to sign
                                    </Button>
                                </div>
                            </>
                        )}
                    </Form>
                ) : (
                    <Form action={action} method="post" className="space-y-4">
                        {({ errors, processing }) => (
                            <>
                                <TextField
                                    label="Type your full name to sign"
                                    name="name"
                                    autoComplete="off"
                                    error={errors.name}
                                    required
                                />
                                <label className="flex items-start gap-2 text-sm text-stone-700">
                                    <input type="checkbox" name="consent" value="1" className="mt-1" required />
                                    <span>
                                        I agree to sign electronically, and that my typed name is my signature on
                                        version {version} of this agreement, exactly as shown above.
                                    </span>
                                </label>
                                {errors.consent && <p className="text-sm text-red-700">{errors.consent}</p>}
                                {newer && (
                                    <label className="flex items-start gap-2 rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-950 ring-1 ring-amber-300">
                                        <input type="checkbox" name="older" value="1" className="mt-1" required />
                                        <span>
                                            I am signing version {version}, not version {newer}.
                                        </span>
                                    </label>
                                )}
                                <div className="flex flex-wrap items-center justify-between gap-3">
                                    <span className="flex flex-wrap gap-4 text-sm">
                                        <button
                                            type="button"
                                            onClick={() => router.post(`${action}/review`)}
                                            className="text-stone-500 underline hover:text-stone-900"
                                        >
                                            Review and propose changes
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => setDeclining(true)}
                                            className="text-stone-500 underline hover:text-stone-900"
                                        >
                                            Decline to sign
                                        </button>
                                    </span>
                                    <Button type="submit" disabled={processing}>
                                        Sign
                                    </Button>
                                </div>
                            </>
                        )}
                    </Form>
                )}
            </Card>
        </div>
    );
}

/**
 * (ai) A long agreement on a phone is many screens tall, with the Sign button at the very end: this bar along the
 * bottom shows how far through you are and goes straight to signing. It hides once the signing form is in view.
 */
function ReadingBar() {
    const [read, setRead] = useState(0);
    const [atForm, setAtForm] = useState(false);
    useEffect(() => {
        const update = () => {
            const form = document.getElementById('sign-here');
            const end = form ? form.offsetTop - window.innerHeight : document.body.scrollHeight - window.innerHeight;
            setRead(end > 0 ? Math.min(1, window.scrollY / end) : 1);
            setAtForm(form ? form.getBoundingClientRect().top < window.innerHeight : false);
        };
        update();
        window.addEventListener('scroll', update, { passive: true });
        window.addEventListener('resize', update);
        return () => {
            window.removeEventListener('scroll', update);
            window.removeEventListener('resize', update);
        };
    }, []);
    if (atForm) return null;
    return (
        <div className="fixed inset-x-0 bottom-0 z-30 border-t border-stone-200 bg-white/95 px-4 py-2 shadow-lg backdrop-blur">
            <div className="mx-auto flex max-w-5xl items-center gap-3 text-sm">
                <div
                    className="h-1.5 flex-1 overflow-hidden rounded-full bg-stone-200"
                    role="progressbar"
                    aria-label="How much of the agreement you've scrolled through"
                    aria-valuenow={Math.round(read * 100)}
                    aria-valuemin={0}
                    aria-valuemax={100}
                >
                    <div className="h-full bg-stone-700" style={{ width: `${Math.round(read * 100)}%` }} />
                </div>
                <span className="text-stone-600 tabular-nums">Read {Math.round(read * 100)}%</span>
                <a href="#sign-here" className="font-medium underline">
                    Go to signing ↓
                </a>
            </div>
        </div>
    );
}
