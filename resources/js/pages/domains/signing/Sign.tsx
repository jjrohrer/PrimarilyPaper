import { Form, Link, router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { Button, Card, Checkbox, ClauseText, Page, TextArea, TextButton, TextField } from '../../../ui';
import { Decisions, type Decision } from '../../../counterparty/Decisions';
import { StandardBadge, type StandardCheck } from '../../../verification/StandardBadge';
import { NetChanges, VersionNotes, type NetChange, type VersionNote } from '../../../versions/NetChanges';
import type { Fingerprint, Section } from '../../../ui';
import { SignatureBlock, type SignedFiles } from '../../../signing/SignatureBlock';
import { useSwapFocus } from '../../../ui/swapFocus';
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
        since_review: {
            since: string;
            changes: NetChange[];
            version_notes: VersionNote[];
            decisions: Decision[];
            review_url: string | null;
        } | null;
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
    // (ai) Signing or declining brings the page back without the form; focus then goes to what happened, which a
    // screen reader reads, instead of falling to the page body (A11Y-51).
    const couldSign = useRef(canSign);
    const answered = couldSign.current && !canSign;
    useEffect(() => {
        couldSign.current = canSign;
    }, [canSign]);

    return (
        <Page
            eyebrow={
                sent_by_me
                    ? `Your copy to sign · version ${version}`
                    : `${sent_by} asks you to sign · version ${version}`
            }
            title={title}
        >
            {!canSign && <Outcome state={state} me={me} focus={answered} />}
            {signing.standard_check && (
                <div className="mb-4">
                    <StandardBadge check={signing.standard_check} />
                </div>
            )}

            {signing.superseded_by && signing.state === 'open' && (
                <p className="mb-4 rounded-md bg-warning-soft px-4 py-3 text-sm text-warning-ink ring-1 ring-warning-line">
                    <span className="font-semibold">Version {signing.superseded_by} has been published.</span> This
                    request is for version {version}, shown below, which does not include changes made since. Ask{' '}
                    {sent_by} to send version {signing.superseded_by} if that is the one you mean to sign.
                </p>
            )}
            {signing.since_review && (
                <div className="mb-6">
                    <Card
                        title={
                            signing.since_review.review_url
                                ? `Since you reviewed version ${signing.since_review.since}`
                                : `Since you opened version ${signing.since_review.since}`
                        }
                    >
                        <div className="space-y-4 text-sm">
                            {signing.since_review.changes.length > 0 && (
                                <div>
                                    <p className="mb-2 font-medium">What changed in version {version}</p>
                                    <VersionNotes notes={signing.since_review.version_notes} />
                                    <NetChanges changes={signing.since_review.changes} />
                                </div>
                            )}
                            {signing.since_review.decisions.length > 0 && (
                                <div>
                                    <p className="mb-2 font-medium">What {sent_by} decided about your proposals</p>
                                    <Decisions decisions={signing.since_review.decisions} mine />
                                </div>
                            )}
                            <p className="text-ink-2">
                                Signing means agreeing to version {version} as it stands below.
                                {signing.since_review.review_url && (
                                    <>
                                        {' '}
                                        If something&apos;s still wrong, don&apos;t sign: say so from{' '}
                                        <a href={signing.since_review.review_url} className="underline">
                                            your review
                                        </a>{' '}
                                        instead.
                                    </>
                                )}
                            </p>
                        </div>
                    </Card>
                </div>
            )}
            {canSign && (
                <p className="mb-3 text-sm text-ink-2">
                    Read the agreement below; you sign at the end.{' '}
                    <a href="#sign-here" className="underline">
                        Go to signing ↓
                    </a>
                </p>
            )}
            <article className="space-y-3 rounded-lg border border-line-soft bg-surface p-6 leading-relaxed [overflow-wrap:anywhere] sm:p-8">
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

function Outcome({ state, me, focus }: { state: Props['signing']['state']; me: Signer; focus: boolean }) {
    const ref = useRef<HTMLParagraphElement>(null);
    useEffect(() => {
        if (focus) ref.current?.focus();
    }, [focus]);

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
            ref={ref}
            tabIndex={-1}
            className={`mb-6 rounded-md px-4 py-3 text-sm ring-1 outline-none focus-visible:outline-2 focus-visible:outline-accent ${good ? 'bg-success-soft text-success-ink ring-success-line' : 'bg-surface-muted text-ink-2 ring-line-soft'}`}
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
    useSwapFocus(declining, 'decline-opener', 'decline-form');

    return (
        <div className="mt-8">
            <Card title={`Sign for ${me.party}${me.organization ? ` (${me.organization})` : ''}`}>
                {declining ? (
                    <Form action={`${action}/decline`} method="post" id="decline-form" className="space-y-3">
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
                                <Checkbox
                                    name="consent"
                                    value="1"
                                    required
                                    label={`I agree to sign electronically, and that my typed name is my signature on version ${version} of this agreement, exactly as shown above.`}
                                />
                                {errors.consent && <p className="text-sm text-danger-ink">{errors.consent}</p>}
                                {newer && (
                                    <div className="rounded-md bg-warning-soft px-3 py-2 ring-1 ring-warning-line">
                                        <Checkbox
                                            name="older"
                                            value="1"
                                            required
                                            label={`I am signing version ${version}, not version ${newer}.`}
                                        />
                                    </div>
                                )}
                                <div className="flex flex-wrap items-center justify-between gap-3">
                                    <span className="flex flex-wrap gap-4 text-sm">
                                        <TextButton onClick={() => router.post(`${action}/review`)}>
                                            Review and propose changes
                                        </TextButton>
                                        <TextButton id="decline-opener" onClick={() => setDeclining(true)}>
                                            Decline to sign
                                        </TextButton>
                                    </span>
                                    <Button type="submit" processing={processing}>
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
        // (ai) Tabbing into the form hides the bar at once, rather than on the next scroll event (A11Y-26).
        const focusIn = (event: FocusEvent) => {
            if (event.target instanceof Node && document.getElementById('sign-here')?.contains(event.target)) {
                setAtForm(true);
            }
        };
        document.addEventListener('focusin', focusIn);
        return () => {
            window.removeEventListener('scroll', update);
            window.removeEventListener('resize', update);
            document.removeEventListener('focusin', focusIn);
        };
    }, []);
    // (ai) Keyboard focus never sits under the bar: anything focused behind it scrolls up clear of it (A11Y-26).
    const bar = useRef<HTMLDivElement>(null);
    useEffect(() => {
        if (atForm) return;
        // (ai) After a frame, because the browser scrolls the focused element into view only after focusin fires.
        const clear = (event: FocusEvent) => {
            const target = event.target;
            if (!(target instanceof Element)) return;
            window.requestAnimationFrame(() => {
                const top = bar.current?.getBoundingClientRect().top;
                const overlap = top === undefined ? 0 : target.getBoundingClientRect().bottom - top;
                if (overlap > 0) window.scrollBy({ top: overlap + 16 });
            });
        };
        document.addEventListener('focusin', clear);
        return () => document.removeEventListener('focusin', clear);
    }, [atForm]);
    if (atForm) return null;
    return (
        <div
            ref={bar}
            className="fixed inset-x-0 bottom-0 z-30 border-t border-line-soft bg-surface/95 px-4 py-2 shadow-pop backdrop-blur"
        >
            <div className="mx-auto flex max-w-5xl items-center gap-3 text-sm">
                <div
                    className="h-1.5 flex-1 overflow-hidden rounded-full bg-line-soft"
                    role="progressbar"
                    aria-label="How much of the agreement you've scrolled through"
                    aria-valuenow={Math.round(read * 100)}
                    aria-valuemin={0}
                    aria-valuemax={100}
                >
                    <div className="h-full bg-action-hover" style={{ width: `${Math.round(read * 100)}%` }} />
                </div>
                <span className="text-ink-2 tabular-nums">Read {Math.round(read * 100)}%</span>
                <a href="#sign-here" className="font-medium underline">
                    Go to signing ↓
                </a>
            </div>
        </div>
    );
}
