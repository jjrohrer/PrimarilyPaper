import { HashFingerprint, SignatureLine } from '../ui';
import type { Fingerprint } from '../ui';
import { when, type Signer } from './SignerList';

export interface SignedFiles {
    text_name: string;
    text_url: string;
    record_name: string;
    record_url: string;
}

/**
 * (ai) The signatures under a signed agreement, as on paper: one box per signer with the side they sign for, their
 * typed signature on a line, and when. It sits after the text, never inside it: the text is what was hashed, and
 * adding signatures to it would change its hash. Once everyone has signed, both files can be downloaded.
 */
export function SignatureBlock({
    signers,
    fingerprint,
    files,
    agreement,
    version,
}: {
    signers: Signer[];
    fingerprint: Fingerprint;
    files: SignedFiles | null;
    /** (ai) The agreement's title and version, for the sentence the signatures agree to. */
    agreement: string;
    version: string;
}) {
    return (
        <section aria-labelledby="signatures" className="mt-8 rounded-lg border border-line bg-surface p-6 sm:p-8">
            <h2 id="signatures" className="text-lg font-semibold">
                Signatures
            </h2>
            <p className="mt-1 text-ink">
                By signing below, each party agrees to enter into{' '}
                <span className="font-semibold">
                    {agreement}, version {version},
                </span>{' '}
                as of its Effective Date.
            </p>
            {/* (ai) The badge stays in view (a tester found it folded away); its details explain the fingerprint. */}
            <div className="mt-2">
                <HashFingerprint fingerprint={fingerprint} />
            </div>

            <div className="mt-6 grid gap-8 sm:grid-cols-2">
                {signers.map((signer) => (
                    <div key={signer.id}>
                        <p className="text-xs font-semibold tracking-wide text-ink-3 uppercase">
                            {signer.party}
                            {signer.organization ? ` · ${signer.organization}` : ''}
                        </p>
                        <div className="mt-3">
                            <SignatureLine
                                state={
                                    signer.state === 'signed'
                                        ? 'signed'
                                        : signer.state === 'declined'
                                          ? 'declined'
                                          : 'pending'
                                }
                                name={signer.signed_name}
                            />
                        </div>
                        <p className="mt-1 text-sm">
                            <span className="text-ink-3">Name: </span>
                            {signer.name}
                            {signer.title && `, ${signer.title}`}
                            {signer.email && <span className="text-ink-3"> · {signer.email}</span>}
                        </p>
                        {signer.notice_address && (
                            <p className="text-sm whitespace-pre-line text-ink-3">
                                Notices to: {signer.notice_address}
                            </p>
                        )}
                        <p className="text-sm text-ink-3">
                            {signer.state === 'signed' && signer.signed_at
                                ? `Signed ${when(signer.signed_at)}`
                                : signer.state === 'declined'
                                  ? 'Declined to sign'
                                  : 'Not signed yet'}
                        </p>
                    </div>
                ))}
            </div>

            {files && (
                <div className="mt-8 border-t border-line-soft pt-4">
                    <p className="text-sm text-ink-2">Download and keep both files.</p>
                    <div className="mt-3 flex flex-wrap gap-2">
                        <a
                            href={files.text_url}
                            download={files.text_name}
                            className="inline-flex items-center rounded-md bg-action px-3 py-1.5 text-sm font-medium text-on-action hover:bg-action-hover"
                        >
                            ↓ Download signed text
                        </a>
                        <a
                            href={files.record_url}
                            download={files.record_name}
                            className="inline-flex items-center rounded-md bg-surface px-3 py-1.5 text-sm font-medium text-ink ring-1 ring-line hover:bg-surface-muted"
                        >
                            ↓ Download signature record
                        </a>
                    </div>
                </div>
            )}
        </section>
    );
}
