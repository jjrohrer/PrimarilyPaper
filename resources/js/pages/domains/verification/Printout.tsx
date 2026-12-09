import { Head, Link } from '@inertiajs/react';

import { ClauseText, HashFingerprint, TextButton } from '../../../ui';
import type { Fingerprint, Section } from '../../../ui';
import { SignatureBlock } from '../../../signing/SignatureBlock';
import { StandardBadge, type StandardCheck } from '../../../verification/StandardBadge';
import { when, type Signer } from '../../../signing/SignerList';

interface Props {
    printout: {
        document_id: string;
        title: string;
        version: string;
        published_at: string;
        sections: Section[];
        fingerprint: Fingerprint;
        verify_url: string;
        /** (ai) The QR code for `verify_url`, as SVG made by the server. */
        qr: string;
        text_url: string;
        text_name: string;
        /** (ai) The same printout as a PDF made on the server, with the exact text attached inside it. */
        pdf_url: string;
        standard_check: StandardCheck | null;
        signatures: { completed_at: string; signers: number; record_number: number | null }[];
        back_url: string;
        back_label: string;
        /** (ai) On a signed copy: the signature block and the signature record. */
        signed: {
            signers: Signer[];
            completed_at: string;
            record_number: number | null;
            record_hash: string | null;
        } | null;
        /** (ai) Before everyone has signed: who will sign, for a blank signature block. */
        pending: Signer[];
    };
}

/**
 * (ai) A published version laid out for paper or PDF ("Print → Save as PDF"): the text, its fingerprint, a QR code to
 * the public verify page, and how anyone can check the copy. A footer with the hash repeats on every printed page.
 */
export default function Printout({ printout }: Props) {
    const { title, version, published_at, sections, fingerprint, verify_url, qr, text_url, text_name, signed } =
        printout;

    return (
        <div className="min-h-screen bg-surface-muted py-8 print:bg-surface print:py-0">
            <Head title={`${title}, version ${version} · Printout`} />
            <main className="contents">
                <div className="mx-auto mb-4 flex max-w-paper flex-wrap items-center justify-between gap-3 px-4 text-sm print:hidden">
                    <Link href={printout.back_url} className="underline">
                        ← {printout.back_label}
                    </Link>
                    <span className="flex flex-wrap items-center gap-3">
                        {signed && <span className="text-ink-3">Signed copy</span>}
                        <a href={text_url} download={text_name} className="underline">
                            Download the text (.txt)
                        </a>
                        <TextButton onClick={() => window.print()}>Print</TextButton>
                        <a
                            href={printout.pdf_url}
                            title="Made on the server, with the exact text attached inside so anyone can check it"
                            className="rounded-md bg-action px-3 py-1.5 font-medium text-on-action hover:bg-action-hover"
                        >
                            Download PDF
                        </a>
                    </span>
                </div>

                <article className="mx-auto max-w-paper bg-surface p-6 sm:p-12 leading-relaxed shadow-raised print:max-w-none print:p-0 print:shadow-none">
                    <header className="mb-8 flex items-start justify-between gap-6 border-b border-line pb-6">
                        <div className="min-w-0">
                            <p className="text-sm text-ink-3">
                                Version {version} · published {when(published_at)}
                            </p>
                            <h1 className="mt-1 text-3xl font-semibold">{title}</h1>
                            <div className="mt-4">
                                <HashFingerprint fingerprint={fingerprint} paper />
                            </div>
                        </div>
                        <figure className="w-32 shrink-0 text-center">
                            <div className="[&>svg]:h-auto [&>svg]:w-full" dangerouslySetInnerHTML={{ __html: qr }} />
                            <figcaption className="mt-1 text-xs leading-tight text-ink-3">Scan to check</figcaption>
                        </figure>
                    </header>

                    <div className="space-y-3">
                        {sections
                            .filter((section) => section.kind !== 'title')
                            .map((section) => (
                                <div
                                    key={section.id}
                                    className="break-inside-avoid-page"
                                    style={{ marginLeft: `${Math.max(0, section.depth - 1) * 1.5}rem` }}
                                >
                                    <ClauseText section={section} titleLevel={1} />
                                </div>
                            ))}
                    </div>

                    {!signed && printout.pending.length > 0 && (
                        <div className="break-inside-avoid">
                            <SignatureBlock
                                signers={printout.pending}
                                fingerprint={fingerprint}
                                files={null}
                                agreement={title}
                                version={version}
                            />
                        </div>
                    )}
                    {signed && (
                        <div className="break-inside-avoid">
                            <SignatureBlock
                                signers={signed.signers}
                                fingerprint={fingerprint}
                                files={null}
                                agreement={title}
                                version={version}
                            />
                            <p className="mt-3 text-xs text-ink-2">
                                Signed by all parties {when(signed.completed_at)}.
                                {signed.record_number && signed.record_hash && (
                                    <>
                                        {' '}
                                        The signature record is record {signed.record_number} in this agreement&apos;s
                                        signing log; its SHA-256 is{' '}
                                        <span className="font-mono break-all">{signed.record_hash}</span>.
                                    </>
                                )}
                            </p>
                        </div>
                    )}

                    {!signed && printout.signatures.length > 0 && (
                        <section className="mt-8 border-t border-line pt-4 text-sm break-inside-avoid">
                            {printout.signatures.map((signed, index) => (
                                <p key={index}>
                                    Signed by all parties ({signed.signers} signer{signed.signers === 1 ? '' : 's'}){' '}
                                    {when(signed.completed_at)}
                                    {signed.record_number && `, record ${signed.record_number} in its signing log`}.
                                </p>
                            ))}
                        </section>
                    )}

                    {printout.standard_check && (
                        <div className="mt-8 break-inside-avoid">
                            <StandardBadge check={printout.standard_check} />
                        </div>
                    )}

                    <section className="mt-8 rounded-md border border-line p-4 text-sm break-inside-avoid">
                        <h2 className="font-semibold">How to check this copy</h2>
                        <ol className="mt-2 list-decimal space-y-1 pl-5">
                            <li>
                                Scan the code or visit <span className="font-mono text-xs break-all">{verify_url}</span>
                                . It names the published version with this fingerprint, and whether it was signed.
                            </li>
                            <li>
                                For the exact text, get the file &ldquo;{text_name}&rdquo; and run{' '}
                                <span className="font-mono text-xs">shasum -a 256</span> on it, or drop it on that page.
                                It must give {fingerprint.hash.slice(0, 16)}&hellip; as printed above.
                            </li>
                            <li>
                                The color strip is derived from the same fingerprint, so a different version looks
                                different at a glance.
                            </li>
                        </ol>
                    </section>
                </article>
            </main>
            <footer className="hidden print:fixed print:inset-x-0 print:bottom-0 print:block print:text-center print:font-mono print:text-xs print:text-ink-3">
                {title} · version {version} · sha256 {fingerprint.hash}
            </footer>
        </div>
    );
}
