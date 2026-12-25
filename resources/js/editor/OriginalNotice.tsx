import { router } from '@inertiajs/react';

import { useState } from 'react';

import { Button, Callout, ConfirmModal, TextButton } from '../ui';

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
    beside,
    onBeside,
    onCopy,
}: {
    agreement: string;
    original: Original;
    /** (ai) Whether the original is showing beside the text (`OriginalPane`). */
    beside: boolean;
    onBeside: () => void;
    /** (ai) Opens "Start a new agreement from this". */
    onCopy: () => void;
}) {
    const [correcting, setCorrecting] = useState(false);
    const download = `/agreements/${agreement}/original`;
    const kind = original.format === 'application/pdf' ? 'PDF' : 'Word file';

    if (original.checked_at) {
        return (
            <Callout tone="neutral" title="The original contract" className="mb-4">
                <p className="mt-1 text-sm">
                    Converted from the original {kind} “{original.file_name}”
                    {original.checked_by ? `, checked by ${original.checked_by}` : ''} on {day(original.checked_at)}.
                    This is the record of the old contract, so it can’t be edited; start the new agreement from a copy.
                </p>
                <div className="mt-3 flex flex-wrap items-center gap-4">
                    <Button onClick={onCopy}>Start a new agreement from this…</Button>
                    {!beside && (
                        <TextButton onClick={onBeside} className="text-sm font-medium">
                            Show the original beside it
                        </TextButton>
                    )}
                    <a href={download} className="text-sm font-medium underline">
                        Download original
                    </a>
                    <TextButton onClick={() => setCorrecting(true)} className="text-sm">
                        Correct the conversion…
                    </TextButton>
                </div>
                <ConfirmModal
                    open={correcting}
                    title="Correct the conversion?"
                    confirm="Open for corrections"
                    onCancel={() => setCorrecting(false)}
                    onConfirm={() => {
                        setCorrecting(false);
                        router.delete(`/agreements/${agreement}/original/check`, { preserveScroll: true });
                    }}
                >
                    The text can be edited again until you mark it as checked, which publishes the corrected version.
                    Agreements already started from it don’t change.
                </ConfirmModal>
            </Callout>
        );
    }

    return (
        <Callout tone="warning" title="Check the conversion against the original" className="mb-4">
            <p className="mt-1 text-sm">
                Converted from the original {kind} “{original.file_name}”
                {original.uploaded_by ? `, uploaded by ${original.uploaded_by}` : ''} on {day(original.uploaded_at)}.
                Correct any conversion errors, then mark it as checked. It is then published as the record of the
                original contract, and you can start the new agreement from it.
            </p>
            <div className="mt-3 flex flex-wrap items-center gap-4">
                <Button onClick={() => router.put(`/agreements/${agreement}/original`, {}, { preserveScroll: true })}>
                    Mark as checked
                </Button>
                {!beside && (
                    <TextButton onClick={onBeside} className="text-sm font-medium">
                        Show the original beside it
                    </TextButton>
                )}
                {/* (ai) A plain link: the file downloads rather than opening as a page. */}
                <a href={download} className="text-sm font-medium underline">
                    Download original
                </a>
            </div>
        </Callout>
    );
}
