import { router } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import { Badge, Button, Card, FileDrop, HashFingerprint, Page, TextArea, TextField } from '../../../ui';
import type { Fingerprint } from '../../../ui';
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
    /** (ai) Earlier conversions of the same standard (before a converter fix) that agreements may still carry. */
    earlier_standard_sha256: string[];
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

    return (
        <Page
            eyebrow="Verify"
            title={known ? 'Fingerprint lookup' : 'Verify an agreement'}
            aside={known?.fingerprint ? <HashFingerprint fingerprint={known.fingerprint} /> : undefined}
        >
            <p className="mb-3 max-w-2xl text-sm text-ink-2">
                Upload a PDF or paste its text. Files are checked in your browser and not uploaded.
            </p>
            {!known && (
                <div className="mb-6 max-w-2xl text-sm text-ink-2">
                    <p>Possible results:</p>
                    <ul className="mt-1 list-disc pl-5">
                        <li>
                            <span className="font-medium text-success-ink">Verified</span>: matches the published and
                            signed text, with the signers.
                        </li>
                        <li>
                            <span className="font-medium text-warning-ink">Verified with warnings</span>: for example,
                            not the signed version.
                        </li>
                        <li>
                            <span className="font-medium text-danger-ink">Modified</span>: changed after issue, with the
                            changed parts.
                        </li>
                        <li>
                            <span className="font-medium">Not found</span>: not published here.
                        </li>
                    </ul>
                </div>
            )}

            <div className="space-y-6">
                {verify && !verify.well_formed && (
                    <p className="rounded-md bg-warning-soft px-4 py-3 text-sm text-warning-ink ring-1 ring-warning-line">
                        &ldquo;{verify.hash}&rdquo; isn’t a SHA-256 fingerprint: those are 64 characters, 0&ndash;9 and
                        a&ndash;f.
                    </p>
                )}

                {known && <Result verify={known} dropped={dropped} />}

                <CheckPdf expected={known?.hash ?? null} onSigned={setDropped} standards={standards} />
                <CheckCopy expected={known?.hash ?? null} />

                {!known && (
                    <details className="rounded-lg border border-line-soft bg-surface p-4 text-sm">
                        <summary className="cursor-pointer font-medium text-ink">Look up a fingerprint</summary>
                        <p className="mt-2 text-ink-2">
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
                <p className="text-sm text-ink-2">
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
            <p className="text-sm text-ink-2">
                A copy whose text produces this fingerprint is identical to this version. The fingerprint identifies the
                text, not the parties.
                {several &&
                    ` ${verify.matches.length} published copies share this text. Each is listed with its signatures.`}
            </p>
            {verify.matches.some((match) => match.title === null) && (
                <p className="mt-2 text-sm text-ink-3">
                    Titles and publication dates are shown only to the parties when signed in. Signings show when and
                    how many signed, not who.
                </p>
            )}
            <ul className="mt-3 divide-y divide-line-soft text-sm">
                {verify.matches.map((match, index) => (
                    <li
                        key={index}
                        className={`py-2 ${dropped && !match.signatures.some((signed) => signed.signed_fingerprint === dropped) ? 'opacity-40' : ''}`}
                    >
                        <span className="text-ink-2">
                            {match.published_at ? `Published ${when(match.published_at)}` : 'Published copy'}
                        </span>
                        {match.signatures.length === 0 ? (
                            <span className="text-ink-3"> · not fully signed</span>
                        ) : (
                            match.signatures.map((signed, at) => (
                                <span
                                    key={at}
                                    className={`block ${dropped && signed.signed_fingerprint === dropped ? 'rounded-sm bg-success-soft p-2 ring-1 ring-success-line' : ''}`}
                                >
                                    {dropped && signed.signed_fingerprint === dropped && (
                                        <span className="block font-medium text-success-ink">
                                            ← Your PDF is this signing
                                        </span>
                                    )}
                                    <span className="font-medium">
                                        ✓ Signed by all parties ({signed.signers} signer
                                        {signed.signers === 1 ? '' : 's'})
                                    </span>{' '}
                                    {when(signed.completed_at)}
                                    {signed.record_number && ` · record ${signed.record_number} in its signing log`}
                                    {signed.signed_fingerprint && (
                                        <span className="block font-mono text-xs break-all text-success-ink">
                                            signed fingerprint {signed.signed_fingerprint}
                                        </span>
                                    )}
                                    {signed.record_hash && (
                                        <span className="block font-mono text-xs break-all text-ink-3">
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
                    <span className="font-medium text-ink">Choose the .txt file you were given</span>
                    <span className="text-ink-3">or drop it here.</span>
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
                <div role="status">
                    {diagnosis && diagnosis.text === text && (
                        <Verdict diagnosis={diagnosis.found} check={null} issued={null} text={text} />
                    )}
                </div>
                {result && (
                    <div className="space-y-1">
                        <p className="font-mono text-xs break-all text-ink-2">Your copy: sha256 {result}</p>
                        {expected ? (
                            result === expected ? (
                                <Badge tone="info">✓ Matches: word for word the version above</Badge>
                            ) : (
                                <Badge tone="blocker">Doesn’t match: this text differs from the version above</Badge>
                            )
                        ) : (
                            <a href={`/verify/${result}`} className="underline">
                                Look up this fingerprint
                            </a>
                        )}
                    </div>
                )}
                <details className="text-ink-3">
                    <summary className="cursor-pointer">Verify offline</summary>
                    <p className="mt-2">
                        Or check it without us:{' '}
                        <code className="rounded-sm bg-surface-muted px-1">shasum -a 256 copy.txt</code> prints the same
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
    // (ai) The verdict shows once every check has answered (or failed), not stepping through "Not found" and
    // "Verified with warnings" on the way, which sighted users saw in red and screen readers spoke (A11Y-44).
    const [settled, setSettled] = useState(true);

    const read = async (file: File) => {
        setSettled(false);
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
        } finally {
            setSettled(true);
        }
    };

    // (ai) Every byte is a file we issued, so its pages are exactly as we drew them: a slip in this browser's reading
    // of the page text must not call it modified (a tester's untouched signed copy read as "Modified").
    const shown: PdfCheck | null =
        check && issued?.issued && check.printed !== null ? { ...check, printed: 'same' } : check;

    return (
        <Card title="Check a PDF">
            <div className="space-y-3 text-sm">
                <FileDrop accept=".pdf,application/pdf" onFile={read}>
                    <span className="font-medium text-ink">Choose the PDF you were sent</span>
                    <span className="text-ink-3">or drop it here. It’s read in this browser, not uploaded.</span>
                </FileDrop>
                {/* (ai) A live region, so a screen reader hears the result while focus stays on the file picker
                    (A11Y-37). */}
                <div role="status" className="space-y-3">
                    {!settled && <p className="text-ink-2">Checking &ldquo;{name}&rdquo;…</p>}
                    {settled && problem && <p className="text-danger-ink">{problem}</p>}
                    {settled && shown?.text && (
                        <Verdict diagnosis={diagnosis} check={shown} issued={issued} text={shown.text} />
                    )}
                    {settled && check && check.attachments.length === 0 && (
                        <p className="text-ink-2">
                            &ldquo;{name}&rdquo; has no attached text, so it can’t be checked this way. PDFs made here
                            carry the exact text inside them; a PDF printed from a browser doesn’t. Check its printed
                            fingerprint instead.
                        </p>
                    )}
                </div>
                {settled && check && check.attachments.length > 0 && (
                    <details className="space-y-2">
                        <summary className="cursor-pointer text-ink-2">Details of each check</summary>
                        <div className="mt-2 space-y-3">
                            {shown && shown.printed && shown.printed !== 'same' && (
                                <div className="space-y-1 rounded-md bg-danger-soft p-3 text-danger-ink ring-1 ring-danger-line">
                                    <p className="font-semibold">
                                        The printed pages don’t say what was signed. Trust the attached text, not the
                                        pages.
                                    </p>
                                    <p>Where they part ways (spaces removed):</p>
                                    <p className="font-mono text-xs break-all">signed: …{shown.printed.signed}…</p>
                                    <p className="font-mono text-xs break-all">printed: …{shown.printed.printed}…</p>
                                </div>
                            )}
                            {check?.standard &&
                                (() => {
                                    const standard = standards.find(
                                        (each) =>
                                            each.standard_sha256 === check.standard ||
                                            each.earlier_standard_sha256.includes(check.standard!),
                                    );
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
                                        <p className="rounded-md bg-warning-soft px-4 py-3 text-warning-ink ring-1 ring-warning-line">
                                            Its Standard Terms (sha256 {check.standard}) aren’t a published standard we
                                            know. Read them in full, not only the Cover Page and Changes.
                                        </p>
                                    );
                                })()}
                            {issued && (
                                <p className="text-ink-2">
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
                                        <span className="ml-2 text-ink-3">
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
                                        className="space-y-2 rounded-md bg-surface-muted p-3"
                                    >
                                        <p>
                                            {isRecord ? 'Signature record' : 'Attached text'}:{' '}
                                            <span className="font-medium">{attachment.name}</span>{' '}
                                            <span className="text-ink-3">
                                                ({attachment.bytes.toLocaleString()} bytes)
                                            </span>
                                        </p>
                                        <p className="font-mono text-xs break-all text-ink-2">
                                            sha256 {attachment.hash}
                                        </p>
                                        {isRecord && attachment.signed && (
                                            <p className="font-mono text-xs break-all text-success-ink">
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
                <details className="text-ink-3">
                    <summary className="cursor-pointer">Verify offline</summary>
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
                        ; run{' '}
                        <code className="rounded-sm bg-surface-muted px-1">python3 check_pdf.py agreement.pdf</code>).
                    </p>
                </details>
            </div>
        </Card>
    );
}
