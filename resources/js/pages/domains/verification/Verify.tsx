import { router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { Badge, Button, Card, FileDrop, HashFingerprint, Page, TextArea, TextField, Wordmark } from '../../../ui';
import type { Fingerprint, SharedProps } from '../../../ui';
import { when } from '../../../signing/SignerList';
import { checkPdf, type PdfCheck } from '../../../verification/checkPdf';
import { StandardBadge } from '../../../verification/StandardBadge';
import { sha256 } from '../../../verification/checkText';
import { type Diagnosis, diagnose } from '../../../verification/diagnose';
import { type Issued, Verdict } from '../../../verification/Verdict';

interface Completed {
    completed_at: string;
    signers: number;
    record_number: number | null;
    record_hash: string | null;
    /** (ai) The last seal of its seal chain: this text, signed by these people, in this order. */
    signed_fingerprint: string | null;
}

interface Standard {
    title: string;
    publisher: string;
    source_url: string;
    source_file: string;
    source_commit: string;
    standard_sha256: string;
}

interface Props {
    standards: Standard[];
    verify: {
        hash: string;
        well_formed: boolean;
        fingerprint: Fingerprint | null;
        matches: { title: string | null; version: string; published_at: string | null; signatures: Completed[] }[];
    } | null;
}

/**
 * (ai) The public verify page, where a printout's QR code leads. It says which published version a SHA-256 is and
 * whether it was signed, and checks a copy of the text in this browser. It never shows an agreement's text.
 */
export default function Verify({ verify, standards }: Props) {
    const [typed, setTyped] = useState('');
    // (ai) The signed fingerprint of a PDF dropped below, to point at the signing it belongs to.
    const [dropped, setDropped] = useState<string | null>(null);
    const known = verify?.well_formed ? verify : null;

    const { viewer } = usePage<SharedProps>().props;

    return (
        <Page
            eyebrow="Check a copy"
            title={known ? 'Is this the agreement?' : 'Check a copy of an agreement'}
            aside={known?.fingerprint ? <HashFingerprint fingerprint={known.fingerprint} /> : undefined}
        >
            {/* (ai) Someone arriving from a QR code or a link should see whose checker this is. */}
            {!viewer && (
                <div className="mb-4">
                    <Wordmark size="large" />
                </div>
            )}
            <p className="mb-3 max-w-2xl text-sm text-stone-600">
                Were you sent an agreement made here? Check that it&apos;s genuine and signed: choose the PDF, or paste
                its text. It&apos;s checked right here in your browser; the file isn&apos;t uploaded.
            </p>
            {!known && (
                <div className="mb-6 max-w-2xl text-sm text-stone-600">
                    <p>You&apos;ll get one of these answers, with what to do next:</p>
                    <ul className="mt-1 list-disc pl-5">
                        <li>
                            <span className="font-medium text-emerald-800">Genuine</span>: exactly what was published
                            and signed, and who signed it.
                        </li>
                        <li>
                            <span className="font-medium text-amber-800">Genuine, but check one thing</span>: for
                            example, it isn&apos;t the version everyone signed.
                        </li>
                        <li>
                            <span className="font-medium text-red-800">Altered</span>: it was changed after it was made,
                            and where.
                        </li>
                        <li>
                            <span className="font-medium">Not one we can vouch for</span>: it wasn&apos;t published
                            here.
                        </li>
                    </ul>
                </div>
            )}

            <div className="space-y-6">
                {verify && !verify.well_formed && (
                    <p className="rounded-md bg-amber-50 px-4 py-3 text-sm text-amber-900 ring-1 ring-amber-300">
                        &ldquo;{verify.hash}&rdquo; isn&apos;t a SHA-256 fingerprint: those are 64 characters, 0&ndash;9
                        and a&ndash;f.
                    </p>
                )}

                {known && <Result verify={known} dropped={dropped} />}

                <CheckPdf expected={known?.hash ?? null} onSigned={setDropped} standards={standards} />
                <CheckCopy expected={known?.hash ?? null} />

                {!known && (
                    <details className="rounded-lg border border-stone-200 bg-white p-4 text-sm">
                        <summary className="cursor-pointer font-medium text-stone-800">
                            Have a fingerprint instead? Look it up
                        </summary>
                        <p className="mt-2 text-stone-600">
                            The fingerprint (SHA-256) is the 64-character code printed at the foot of every page.
                        </p>
                        <form
                            className="mt-3 flex flex-wrap items-end gap-3"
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
                    </details>
                )}
            </div>
        </Page>
    );
}

function Result({ verify, dropped }: { verify: NonNullable<Props['verify']>; dropped: string | null }) {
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
                    {first.title ? `${first.title}, version ${first.version}` : `Version ${first.version}`}
                </span>
            }
        >
            <p className="text-sm text-stone-700">
                The fingerprint identifies the wording, not the deal: two agreements with exactly the same words share
                it. Who signed, and when, is in each signing below, with its own signed fingerprint. A copy whose text
                hashes to this fingerprint is word for word this version.
                {several &&
                    ` Identical text was published ${verify.matches.length} times (a template before anyone filled it in, say), so each is listed with its own signatures.`}
            </p>
            {verify.matches.some((match) => match.title === null) && (
                <p className="mt-2 text-sm text-stone-500">
                    The agreement&apos;s name and when it was published are shown only to its parties (sign in with the
                    address it was sent to). The signings below say when and how many signed, never who.
                </p>
            )}
            <ul className="mt-3 divide-y divide-stone-200 text-sm">
                {verify.matches.map((match, index) => (
                    <li
                        key={index}
                        className={`py-2 ${dropped && !match.signatures.some((signed) => signed.signed_fingerprint === dropped) ? 'opacity-40' : ''}`}
                    >
                        <span className="text-stone-600">
                            {match.published_at ? `Published ${when(match.published_at)}` : 'A published copy'}
                        </span>
                        {match.signatures.length === 0 ? (
                            <span className="text-stone-500"> · not signed by everyone yet</span>
                        ) : (
                            match.signatures.map((signed, at) => (
                                <span
                                    key={at}
                                    className={`block ${dropped && signed.signed_fingerprint === dropped ? 'rounded bg-emerald-50 p-2 ring-1 ring-emerald-300' : ''}`}
                                >
                                    {dropped && signed.signed_fingerprint === dropped && (
                                        <span className="block font-medium text-emerald-800">
                                            ← Your PDF is this signing
                                        </span>
                                    )}
                                    <span className="font-medium">
                                        ✓ Signed by all {signed.signers} signer{signed.signers === 1 ? '' : 's'}
                                    </span>{' '}
                                    {when(signed.completed_at)}
                                    {signed.record_number && ` · record ${signed.record_number} in its signing log`}
                                    {signed.signed_fingerprint && (
                                        <span className="block font-mono text-xs break-all text-emerald-800">
                                            signed fingerprint {signed.signed_fingerprint}
                                        </span>
                                    )}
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
    const [diagnosis, setDiagnosis] = useState<{ text: string; found: Diagnosis | null } | null>(null);
    const check = async (value: string) => setResult(value.trim() ? await sha256(value) : null);
    // (ai) Diagnose once typing pauses: only the title and part fingerprints go to the server.
    useEffect(() => {
        if (!text.trim()) {
            setDiagnosis(null);
            return;
        }
        const timer = window.setTimeout(async () => setDiagnosis({ text, found: await diagnose(text) }), 500);
        return () => window.clearTimeout(timer);
    }, [text]);

    return (
        <Card title="Check your copy of the text">
            <div className="space-y-3 text-sm">
                <FileDrop
                    accept=".txt,text/plain"
                    onFile={async (file) => {
                        const content = await file.text();
                        setText(content);
                        await check(content);
                    }}
                >
                    <span className="font-medium text-stone-800">Choose the .txt file you were given</span>
                    <span className="text-stone-500">or drop it here.</span>
                </FileDrop>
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
                {diagnosis && diagnosis.text === text && (
                    <Verdict diagnosis={diagnosis.found} check={null} issued={null} text={text} />
                )}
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
                <details className="text-stone-500">
                    <summary className="cursor-pointer">Check it without us (for technical people)</summary>
                    <p className="mt-2">
                        Or check it without us:{' '}
                        <code className="rounded bg-stone-100 px-1">shasum -a 256 copy.txt</code> prints the same
                        fingerprint for a file with plain (LF) line endings. A Windows (CRLF) copy hashes differently
                        there; this page reads it either way.
                    </p>
                </details>
            </div>
        </Card>
    );
}

/**
 * (ai) Checks one of our PDFs in the browser: the exact text is attached inside it, so hash that and compare it with
 * the fingerprint the PDF states about itself, and with the fingerprint this page is about (when there is one).
 */
function CheckPdf({
    expected,
    onSigned,
    standards,
}: {
    expected: string | null;
    onSigned: (signed: string | null) => void;
    standards: Standard[];
}) {
    const [name, setName] = useState<string | null>(null);
    const [check, setCheck] = useState<PdfCheck | null>(null);
    const [problem, setProblem] = useState<string | null>(null);
    // (ai) Whether this exact file (every byte) is one the app issued: the only check that vouches for what the pages
    // look like, since a PDF can draw different shapes for the text it encodes.
    const [issued, setIssued] = useState<Issued | null>(null);
    const [diagnosis, setDiagnosis] = useState<Diagnosis | null>(null);

    const read = async (file: File) => {
        setName(file.name);
        setCheck(null);
        setProblem(null);
        setIssued(null);
        setDiagnosis(null);
        try {
            const bytes = await file.arrayBuffer();
            const result = await checkPdf(bytes);
            setCheck(result);
            const digest = await crypto.subtle.digest('SHA-256', bytes);
            const sha = Array.from(new Uint8Array(digest), (byte) => byte.toString(16).padStart(2, '0')).join('');
            if (result.text) setDiagnosis(await diagnose(result.text));
            const textHash = result.stated[0] ?? '';
            try {
                const response = await fetch(`/verify/pdf/${sha}?text=${textHash}`, {
                    headers: { Accept: 'application/json' },
                });
                if (response.ok) setIssued({ sha, size: bytes.byteLength, ...(await response.json()) });
            } catch {
                // (ai) Offline or blocked: the other checks still stand; the file check just doesn't show.
            }
            onSigned(result.attachments.find((attachment) => attachment.signed)?.signed ?? null);
        } catch {
            setProblem('That file couldn’t be read as a PDF.');
        }
    };

    return (
        <Card title="Check a PDF">
            <div className="space-y-3 text-sm">
                <FileDrop accept=".pdf,application/pdf" onFile={read}>
                    <span className="font-medium text-stone-800">Choose the PDF you were sent</span>
                    <span className="text-stone-500">
                        or drop it here. It&apos;s read in this browser, not uploaded.
                    </span>
                </FileDrop>
                {problem && <p className="text-red-700">{problem}</p>}
                {check?.text && <Verdict diagnosis={diagnosis} check={check} issued={issued} text={check.text} />}
                {check && check.attachments.length === 0 && (
                    <p className="text-stone-600">
                        &ldquo;{name}&rdquo; has no attached text, so it can&apos;t be checked this way. PDFs made here
                        carry the exact text inside them; a PDF printed from a browser doesn&apos;t. Check its printed
                        fingerprint instead.
                    </p>
                )}
                {check && check.attachments.length > 0 && (
                    <details className="space-y-2">
                        <summary className="cursor-pointer text-stone-600">Details of each check</summary>
                        <div className="mt-2 space-y-3">
                            {check && check.printed && check.printed !== 'same' && (
                                <div className="space-y-1 rounded-md bg-red-50 p-3 text-red-900 ring-1 ring-red-300">
                                    <p className="font-semibold">
                                        The printed pages don&apos;t say what was signed. Trust the attached text, not
                                        the pages.
                                    </p>
                                    <p>Where they part ways (spaces removed):</p>
                                    <p className="font-mono text-xs break-all">signed: …{check.printed.signed}…</p>
                                    <p className="font-mono text-xs break-all">printed: …{check.printed.printed}…</p>
                                </div>
                            )}
                            {check?.standard &&
                                (() => {
                                    const standard = standards.find((each) => each.standard_sha256 === check.standard);
                                    return standard ? (
                                        <StandardBadge
                                            check={{
                                                name: `${standard.publisher} ${standard.title}`,
                                                expected: standard.standard_sha256,
                                                actual: check.standard,
                                                matches: true,
                                                source_url: standard.source_url,
                                                source_file: standard.source_file,
                                                source_commit: standard.source_commit,
                                            }}
                                        />
                                    ) : (
                                        <p className="rounded-md bg-amber-50 px-4 py-3 text-amber-900 ring-1 ring-amber-300">
                                            Its Standard Terms (sha256 {check.standard}) aren&apos;t a published
                                            standard we know. Read them in full, not only the Cover Page and Changes.
                                        </p>
                                    );
                                })()}
                            {issued && (
                                <p className="text-stone-600">
                                    {issued.issued
                                        ? `✓ This exact file is byte for byte a PDF we issued (${issued.signed ? 'the signed copy' : 'the published version'}, version ${issued.version}).`
                                        : 'We have no record of issuing this exact file.'}{' '}
                                    This file is {issued.size.toLocaleString('en-US')} bytes; the About page of a PDF we
                                    made states its own size.{' '}
                                    <span className="font-mono text-xs break-all">File sha256 {issued.sha}</span>
                                </p>
                            )}
                            {check?.printed === 'same' && (
                                <p>
                                    <Badge tone="info">✓ The text behind the pages matches the signed words</Badge>
                                    {check.older && (
                                        <span className="ml-2 text-stone-500">
                                            (an older PDF: its pages leave out the sentence that introduces the Changes)
                                        </span>
                                    )}
                                </p>
                            )}
                            {check?.attachments.map((attachment) => {
                                const isText = check.stated.includes(attachment.hash);
                                const isRecord = check.records.includes(attachment.hash);
                                const signsThis = attachment.names.length > 0;
                                return (
                                    <div
                                        key={attachment.name + attachment.hash}
                                        className="space-y-2 rounded-md bg-stone-50 p-3"
                                    >
                                        <p>
                                            {isRecord ? 'Signature record' : 'Attached text'}:{' '}
                                            <span className="font-medium">{attachment.name}</span>{' '}
                                            <span className="text-stone-500">
                                                ({attachment.bytes.toLocaleString()} bytes)
                                            </span>
                                        </p>
                                        <p className="font-mono text-xs break-all text-stone-600">
                                            sha256 {attachment.hash}
                                        </p>
                                        {isRecord && attachment.signed && (
                                            <p className="font-mono text-xs break-all text-emerald-800">
                                                signed fingerprint {attachment.signed}
                                            </p>
                                        )}
                                        <div className="flex flex-wrap gap-2">
                                            {isText && (
                                                <Badge tone="info">
                                                    ✓ Matches the text fingerprint written into the PDF
                                                </Badge>
                                            )}
                                            {isRecord && (
                                                <Badge tone="info">
                                                    ✓ Matches the record fingerprint written into the PDF
                                                </Badge>
                                            )}
                                            {isRecord &&
                                                (signsThis ? (
                                                    <Badge tone="info">
                                                        ✓ Names this text: the signatures are on it
                                                    </Badge>
                                                ) : (
                                                    <Badge tone="blocker">Doesn’t name this PDF’s text</Badge>
                                                ))}
                                            {isRecord &&
                                                attachment.signed &&
                                                (check.signed.includes(attachment.signed) ? (
                                                    <Badge tone="info">✓ Its seals give the signed fingerprint</Badge>
                                                ) : (
                                                    <Badge tone="blocker">
                                                        Its seals don’t give the signed fingerprint
                                                    </Badge>
                                                ))}
                                            {!isText && !isRecord && (
                                                <Badge tone="blocker">
                                                    {check.stated.length > 0
                                                        ? 'Doesn’t match the fingerprints written into the PDF: it was changed'
                                                        : 'The PDF doesn’t state a fingerprint'}
                                                </Badge>
                                            )}
                                            {expected &&
                                                !isRecord &&
                                                (attachment.hash === expected ? (
                                                    <Badge tone="info">✓ Word for word the version above</Badge>
                                                ) : (
                                                    <Badge tone="blocker">
                                                        A different text from the version above
                                                    </Badge>
                                                ))}
                                        </div>
                                        {!isRecord && attachment.hash !== expected && (
                                            <a href={`/verify/${attachment.hash}`} className="underline">
                                                {isText
                                                    ? 'See which version this is, and whether it was signed'
                                                    : 'Look up the fingerprint of the text it carries now'}
                                            </a>
                                        )}
                                    </div>
                                );
                            })}
                        </div>
                    </details>
                )}
                <details className="text-stone-500">
                    <summary className="cursor-pointer">Check it without us (for technical people)</summary>
                    <p className="mt-2">
                        Or check it without us:{' '}
                        <a href="/verify/check_pdf.py" className="underline">
                            check_pdf.py
                        </a>{' '}
                        is a short open-source script that does the same on your own computer (source on{' '}
                        <a
                            href="https://github.com/jjrohrer/PrimarilyPaper/blob/main/resources/checker/check_pdf.py"
                            className="underline"
                        >
                            GitHub
                        </a>
                        ; run <code className="rounded bg-stone-100 px-1">python3 check_pdf.py agreement.pdf</code>).
                    </p>
                </details>
            </div>
        </Card>
    );
}
