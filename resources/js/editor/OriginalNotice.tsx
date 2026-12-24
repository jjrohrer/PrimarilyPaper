import { router } from '@inertiajs/react';

import { Button, Callout } from '../ui';

export interface Original {
    file_name: string;
    format: string;
    size: number;
    sha256: string;
    uploaded_by: string | null;
    uploaded_at: string;
    checked_by: string | null;
    checked_at: string | null;
}

const day = (at: string) => new Date(at).toLocaleDateString([], { dateStyle: 'medium' });

/**
 * (ai) On an imported agreement: the file it was converted from. Until someone checks the conversion against that
 * file it asks for the check; marking it checked publishes the text as the original, so later edits are the new
 * version and every comparison starts from the contract as signed.
 */
export function OriginalNotice({
    agreement,
    original,
    onCopy,
}: {
    agreement: string;
    original: Original;
    /** (ai) Opens "Start a new agreement from this". */
    onCopy: () => void;
}) {
    const download = `/agreements/${agreement}/original`;
    const kind = original.format === 'application/pdf' ? 'PDF' : 'Word file';

    if (original.checked_at) {
        return (
            <Callout tone="neutral" title="The original contract" className="mb-4">
                <p className="mt-1 text-sm">
                    Converted from the original {kind} “{original.file_name}”
                    {original.checked_by ? `, checked by ${original.checked_by}` : ''} on {day(original.checked_at)}.
                    Start the new agreement from a copy, so this one stays as the record of the old contract.
                </p>
                <div className="mt-3 flex flex-wrap items-center gap-4">
                    <Button onClick={onCopy}>Start a new agreement from this</Button>
                    <a href={download} className="text-sm font-medium underline">
                        Download original
                    </a>
                </div>
            </Callout>
        );
    }

    return (
        <Callout tone="warning" title="Check the conversion against the original" className="mb-4">
            <p className="mt-1 text-sm">
                Converted from the original {kind} “{original.file_name}”
                {original.uploaded_by ? `, uploaded by ${original.uploaded_by}` : ''} on {day(original.uploaded_at)}.
                Correct any conversion errors, then mark it as checked. It is published as version 1.0, the record of
                the original contract, and you can start the new agreement from it.
            </p>
            <p className="mt-1 font-mono text-xs break-all opacity-80">Original file: sha256 {original.sha256}</p>
            <div className="mt-3 flex flex-wrap items-center gap-4">
                <Button onClick={() => router.put(`/agreements/${agreement}/original`, {}, { preserveScroll: true })}>
                    Mark as checked
                </Button>
                {/* (ai) A plain link: the file downloads rather than opening as a page. */}
                <a href={download} className="text-sm font-medium underline">
                    Download original
                </a>
            </div>
        </Callout>
    );
}
