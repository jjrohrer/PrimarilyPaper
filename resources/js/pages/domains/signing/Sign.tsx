import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import { Button, Card, ClauseText, Page, TextArea, TextField } from '../../../ui';
import { StandardBadge, type StandardCheck } from '../../../verification/StandardBadge';
import type { Fingerprint, Section } from '../../../ui';
import { SignatureBlock, type SignedFiles } from '../../../signing/SignatureBlock';
import { when, type Signer } from '../../../signing/SignerList';

interface Props {
    signing: {
        /** (ai) Where Sign and Decline post: the emailed link's address, or the signer's page in the app. */
        action: string;
        title: string;
        version: string;
        sent_by: string;
        sent_by_me: boolean;
        standard_check: StandardCheck | null;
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

            <article className="space-y-3 rounded-lg border border-stone-200 bg-white p-6 leading-relaxed sm:p-8">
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
            {files && (
                <p className="mt-3 text-sm">
                    <Link href={`${action}/printout`} className="underline">
                        Printout and PDF
                    </Link>{' '}
                    <span className="text-stone-500">with the signatures and a code anyone can scan to check it</span>
                </p>
            )}

            {canSign && <SignatureForm action={action} me={me} version={version} hash={fingerprint.hash} />}
        </Page>
    );
}

function Outcome({ state, me }: { state: Props['signing']['state']; me: Signer }) {
    const text =
        me.state === 'signed' && me.signed_at
            ? `You signed as “${me.signed_name}” on ${when(me.signed_at)}.${state === 'completed' ? ' Everyone has signed; the signed text was emailed to you.' : ' You’ll get the signed text by email once everyone has signed.'}`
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

function SignatureForm({ action, me, version, hash }: { action: string; me: Signer; version: string; hash: string }) {
    const [declining, setDeclining] = useState(false);

    return (
        <div className="mt-8">
            <Card title={`Sign for ${me.party}${me.organization ? ` (${me.organization})` : ''}`}>
                {declining ? (
                    <Form action={`${action}/decline`} method="post" className="space-y-3">
                        {({ errors, processing }) => (
                            <>
                                <TextArea
                                    label="Why are you declining? (optional; the sender will see this)"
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
                                    defaultValue={me.name}
                                    autoComplete="name"
                                    error={errors.name}
                                    required
                                />
                                <label className="flex items-start gap-2 text-sm text-stone-700">
                                    <input type="checkbox" name="consent" value="1" className="mt-1" required />
                                    <span>
                                        I agree to sign electronically, and that my typed name is my signature on
                                        version {version} of this agreement, whose SHA-256 is{' '}
                                        <span className="font-mono text-xs break-all">{hash}</span>.
                                    </span>
                                </label>
                                {errors.consent && <p className="text-sm text-red-700">{errors.consent}</p>}
                                <div className="flex flex-wrap items-center justify-between gap-3">
                                    <button
                                        type="button"
                                        onClick={() => setDeclining(true)}
                                        className="text-sm text-stone-500 underline hover:text-stone-900"
                                    >
                                        Decline to sign
                                    </button>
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
