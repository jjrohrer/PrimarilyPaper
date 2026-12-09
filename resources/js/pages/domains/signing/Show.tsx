import { Link } from '@inertiajs/react';

import { ClauseText, HashFingerprint, Page } from '../../../ui';
import type { Fingerprint, Section } from '../../../ui';
import { SignatureBlock, type SignedFiles } from '../../../signing/SignatureBlock';
import { when, type Signer } from '../../../signing/SignerList';

interface Props {
    copy: {
        document_id: string;
        title: string;
        version: string;
        sent_by: string;
        state: 'open' | 'completed' | 'declined' | 'cancelled';
        completed_at: string | null;
        signers: Signer[];
        sections: Section[];
        fingerprint: Fingerprint;
        files: SignedFiles | null;
        record_number: number | null;
        record_hash: string | null;
    };
}

const stateLine = {
    open: 'Out for signature',
    completed: 'Signed copy',
    declined: 'Declined',
    cancelled: 'Withdrawn',
};

/**
 * (ai) One signature request as its signed copy: the exact text that was sent (in the order it was hashed), then
 * the signature block, then the files to keep.
 */
export default function Show({ copy }: Props) {
    return (
        <Page
            eyebrow={`${stateLine[copy.state]} · version ${copy.version}${copy.completed_at ? ` · completed ${when(copy.completed_at)}` : ''}`}
            title={copy.title}
            aside={<HashFingerprint fingerprint={copy.fingerprint} />}
        >
            <p className="mb-6 text-sm text-stone-600">
                Sent by {copy.sent_by}.{' '}
                <Link href={`/agreements/${copy.document_id}/signatures`} className="underline">
                    All signature requests
                </Link>
                {copy.files && (
                    <>
                        {' '}
                        ·{' '}
                        <Link href={copy.files.text_url.replace(/\/files\/text$/, '/printout')} className="underline">
                            Printout and PDF
                        </Link>
                    </>
                )}
            </p>
            <article className="space-y-3 rounded-lg border border-stone-200 bg-white p-6 leading-relaxed sm:p-8">
                {copy.sections.map((section) => (
                    <div key={section.id} style={{ marginLeft: `${Math.max(0, section.depth - 1) * 1.5}rem` }}>
                        <ClauseText section={section} />
                    </div>
                ))}
            </article>
            <SignatureBlock
                signers={copy.signers}
                fingerprint={copy.fingerprint}
                files={copy.files}
                agreement={copy.title}
                version={copy.version}
            />
            {copy.record_number && copy.record_hash && (
                <p className="mt-3 text-xs text-stone-500">
                    The signature record is record {copy.record_number} in this agreement&apos;s signing log. Its
                    SHA-256 is <span className="font-mono break-all">{copy.record_hash}</span>.
                </p>
            )}
        </Page>
    );
}
