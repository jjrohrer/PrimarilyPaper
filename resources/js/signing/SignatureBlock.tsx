import { HashFingerprint } from '../ui';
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
        <section aria-labelledby="signatures" className="mt-8 rounded-lg border border-stone-300 bg-white p-6 sm:p-8">
            <h2 id="signatures" className="text-lg font-semibold">
                Signatures
            </h2>
            <p className="mt-1 text-stone-800">
                By signing below, each party agrees to enter into{' '}
                <span className="font-semibold">
                    {agreement}, version {version},
                </span>{' '}
                as of its Effective Date.
            </p>
            <p className="mt-1 text-sm text-stone-600">
                The signatures sit outside the signed text, which has this fingerprint:
            </p>
            <div className="mt-3">
                <HashFingerprint fingerprint={fingerprint} />
            </div>

            <div className="mt-6 grid gap-8 sm:grid-cols-2">
                {signers.map((signer) => (
                    <div key={signer.id}>
                        <p className="text-xs font-semibold tracking-wide text-stone-500 uppercase">
                            {signer.party}
                            {signer.organization ? ` · ${signer.organization}` : ''}
                        </p>
                        <p
                            className={`mt-3 min-h-10 border-b border-stone-400 pb-1 font-serif text-2xl italic ${signer.state === 'signed' ? 'text-indigo-950' : 'text-stone-300'}`}
                        >
                            {signer.state === 'signed'
                                ? signer.signed_name
                                : signer.state === 'declined'
                                  ? 'Declined'
                                  : ''}
                        </p>
                        <p className="mt-1 text-sm">
                            {signer.name}
                            {signer.title && `, ${signer.title}`}
                            {signer.email && <span className="text-stone-500"> · {signer.email}</span>}
                        </p>
                        {signer.notice_address && (
                            <p className="text-sm whitespace-pre-line text-stone-500">
                                Notices to: {signer.notice_address}
                            </p>
                        )}
                        <p className="text-sm text-stone-500">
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
                <div className="mt-8 border-t border-stone-200 pt-4">
                    <p className="text-sm text-stone-600">
                        Keep both files. Running <code className="font-mono text-xs">shasum -a 256</code> on the signed
                        text prints the hash above.
                    </p>
                    <div className="mt-3 flex flex-wrap gap-2">
                        <a
                            href={files.text_url}
                            download={files.text_name}
                            className="inline-flex items-center rounded-md bg-stone-900 px-3 py-1.5 text-sm font-medium text-white hover:bg-stone-700"
                        >
                            ↓ Signed text
                        </a>
                        <a
                            href={files.record_url}
                            download={files.record_name}
                            className="inline-flex items-center rounded-md bg-white px-3 py-1.5 text-sm font-medium text-stone-900 ring-1 ring-stone-300 hover:bg-stone-100"
                        >
                            ↓ Signature record
                        </a>
                    </div>
                </div>
            )}
        </section>
    );
}
