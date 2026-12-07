import { router } from '@inertiajs/react';
import { useState } from 'react';

import { Badge, Button, Card, HashFingerprint, Page, TextArea, TextField } from '../../../ui';
import type { Fingerprint } from '../../../ui';
import { when } from '../../../signing/SignerList';
import { sha256 } from '../../../verification/checkText';

interface Completed {
    completed_at: string;
    signers: number;
    record_number: number | null;
    record_hash: string | null;
}

interface Props {
    verify: {
        hash: string;
        well_formed: boolean;
        fingerprint: Fingerprint | null;
        matches: { title: string; version: string; published_at: string; signatures: Completed[] }[];
    } | null;
}

/**
 * (ai) The public verify page, where a printout's QR code leads. It says which published version a SHA-256 is and
 * whether it was signed, and checks a copy of the text in this browser. It never shows an agreement's text.
 */
export default function Verify({ verify }: Props) {
    const [typed, setTyped] = useState('');
    const known = verify?.well_formed ? verify : null;

    return (
        <Page
            eyebrow="Check a copy"
            title={known ? 'Is this the agreement?' : 'Check an agreement’s fingerprint'}
            aside={known?.fingerprint ? <HashFingerprint fingerprint={known.fingerprint} /> : undefined}
        >
            <p className="mb-6 max-w-2xl text-sm text-stone-600">
                Every published agreement has a SHA-256 fingerprint of its exact text, printed on every copy. This page
                says which version a fingerprint belongs to, and checks your copy of the text right here in your
                browser. Nothing you paste or drop is sent anywhere.
            </p>

            <div className="space-y-6">
                {verify && !verify.well_formed && (
                    <p className="rounded-md bg-amber-50 px-4 py-3 text-sm text-amber-900 ring-1 ring-amber-300">
                        &ldquo;{verify.hash}&rdquo; isn&apos;t a SHA-256 fingerprint: those are 64 characters, 0&ndash;9
                        and a&ndash;f.
                    </p>
                )}

                {known && <Result verify={known} />}

                {!known && (
                    <Card title="Look up a fingerprint">
                        <form
                            className="flex flex-wrap items-end gap-3"
                            onSubmit={(event) => {
                                event.preventDefault();
                                router.get(`/verify/${typed.trim().toLowerCase()}`);
                            }}
                        >
                            <div className="min-w-0 flex-1">
                                <TextField
                                    label="SHA-256 (64 characters)"
                                    name="hash"
                                    value={typed}
                                    onChange={(event) => setTyped(event.target.value)}
                                    className="font-mono"
                                    required
                                />
                            </div>
                            <Button type="submit">Look it up</Button>
                        </form>
                    </Card>
                )}

                <CheckCopy expected={known?.hash ?? null} />
            </div>
        </Page>
    );
}

function Result({ verify }: { verify: NonNullable<Props['verify']> }) {
    if (verify.matches.length === 0) {
        return (
            <Card title={<Badge tone="blocker">Not a published version we know</Badge>}>
                <p className="text-sm text-stone-700">
                    No published agreement here has this fingerprint. If your copy says it came from us, it may have
                    been changed since it was printed, or the fingerprint was copied wrongly. Ask whoever sent it for
                    the original.
                </p>
            </Card>
        );
    }

    // (ai) The title is part of the hashed text, so every match has the same title and version.
    const [first] = verify.matches;
    const several = verify.matches.length > 1;

    return (
        <Card
            title={
                <span className="flex flex-wrap items-center gap-2">
                    <Badge tone="info">✓ Published version</Badge>
                    {first.title}, version {first.version}
                </span>
            }
        >
            <p className="text-sm text-stone-700">
                A copy whose text hashes to this fingerprint is word for word this version.
                {several &&
                    ` Identical text was published ${verify.matches.length} times (a template before anyone filled it in, say), so each is listed with its own signatures.`}
            </p>
            <ul className="mt-3 divide-y divide-stone-200 text-sm">
                {verify.matches.map((match, index) => (
                    <li key={index} className="py-2">
                        <span className="text-stone-600">Published {when(match.published_at)}</span>
                        {match.signatures.length === 0 ? (
                            <span className="text-stone-500"> · not signed by everyone yet</span>
                        ) : (
                            match.signatures.map((signed, at) => (
                                <span key={at} className="block">
                                    <span className="font-medium">
                                        ✓ Signed by all {signed.signers} signer{signed.signers === 1 ? '' : 's'}
                                    </span>{' '}
                                    {when(signed.completed_at)}
                                    {signed.record_number && ` · record ${signed.record_number} in its signing log`}
                                    {signed.record_hash && (
                                        <span className="block font-mono text-xs break-all text-stone-500">
                                            signature record sha256 {signed.record_hash}
                                        </span>
                                    )}
                                </span>
                            ))
                        )}
                    </li>
                ))}
            </ul>
        </Card>
    );
}

/** (ai) Hashes a dropped .txt or pasted text in the browser and compares it with the fingerprint being checked. */
function CheckCopy({ expected }: { expected: string | null }) {
    const [text, setText] = useState('');
    const [result, setResult] = useState<string | null>(null);
    const check = async (value: string) => setResult(value.trim() ? await sha256(value) : null);

    return (
        <Card title="Check your copy of the text">
            <div className="space-y-3 text-sm">
                <label className="block">
                    <span className="font-medium text-stone-700">The .txt file you were given</span>
                    <input
                        type="file"
                        accept=".txt,text/plain"
                        className="mt-1 block text-sm"
                        onChange={async (event) => {
                            const file = event.target.files?.[0];
                            if (!file) return;
                            const content = await file.text();
                            setText(content);
                            await check(content);
                        }}
                    />
                </label>
                <TextArea
                    label="Or paste the text"
                    name="text"
                    rows={5}
                    value={text}
                    onChange={(event) => {
                        setText(event.target.value);
                        void check(event.target.value);
                    }}
                />
                {result && (
                    <div className="space-y-1">
                        <p className="font-mono text-xs break-all text-stone-600">Your copy: sha256 {result}</p>
                        {expected ? (
                            result === expected ? (
                                <Badge tone="info">✓ Matches: word for word the version above</Badge>
                            ) : (
                                <Badge tone="blocker">
                                    Doesn&apos;t match: this text differs from the version above
                                </Badge>
                            )
                        ) : (
                            <a href={`/verify/${result}`} className="underline">
                                Look up this fingerprint
                            </a>
                        )}
                    </div>
                )}
                <p className="text-stone-500">
                    Or check it without us: <code className="rounded bg-stone-100 px-1">shasum -a 256 copy.txt</code>{' '}
                    prints the same fingerprint for the file.
                </p>
            </div>
        </Card>
    );
}
