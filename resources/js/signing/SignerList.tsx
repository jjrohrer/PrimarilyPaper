import { Form } from '@inertiajs/react';
import { useId, useState } from 'react';

import { Button, TextButton, TextField } from '../ui';
import { useSwapFocus } from '../ui/swapFocus';

/** (ai) Who signs an agreement and where each of them is: waiting, opened, signed (with the typed name), declined. */

export type SignerState = 'waiting' | 'viewed' | 'signed' | 'declined';

export interface Signer {
    id: string;
    party: string;
    organization: string | null;
    name: string;
    /** (ai) Their title when signing for a company ("CEO"). */
    title: string | null;
    /** (ai) Where notices under the agreement go. */
    notice_address: string | null;
    email: string | null;
    state: SignerState;
    signed_at: string | null;
    signed_name: string | null;
    decline_reason: string | null;
    reminded_at: string | null;
    /** (ai) The sender's team may send a reminder now (once a day at most). */
    can_remind: boolean;
}

export const when = (at: string) => new Date(at).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' });

/**
 * (ai) `remindAt`: where to post a reminder for a signer, given their id; only the sender's team gets this, on an open
 * request.
 */
export function SignerList({
    signers,
    remindAt,
    viewerEmail,
    closed,
    canMove = false,
}: {
    signers: Signer[];
    /** (ai) The viewer sent the request, so may change where a signer's link goes. */
    canMove?: boolean;
    /** (ai) Why the request is closed, if it is: then nobody still to sign is "waiting". */
    closed?: 'withdrawn' | 'declined';
    remindAt?: (signer: string) => string;
    /** (ai) The viewer's own row gets no "Get a new link": they sign from the app. */
    viewerEmail?: string;
}) {
    // (ai) `remindAt` gives …/signers/{id}/reminders; the fresh-link action sits beside it at …/links.
    return (
        <ul className="divide-y divide-line-soft">
            {signers.map((signer) => (
                <li
                    key={signer.id}
                    className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 py-2 text-sm"
                >
                    <span>
                        <span className="font-medium">{signer.name}</span>
                        {signer.email && <span className="text-ink-3"> · {signer.email}</span>}
                        <span className="block text-ink-2">
                            {signer.organization ? `for ${signer.organization}` : 'as an individual'}
                            {signer.title && `, ${signer.title}`}
                        </span>
                    </span>
                    <span className="text-right">
                        <SignerStatus signer={signer} closed={closed} />
                        {remindAt && (
                            <Reminder
                                signer={signer}
                                action={remindAt(signer.id)}
                                mine={!!viewerEmail && signer.email?.toLowerCase() === viewerEmail.toLowerCase()}
                                canMove={canMove}
                            />
                        )}
                    </span>
                </li>
            ))}
        </ul>
    );
}

function SignerStatus({ signer, closed }: { signer: Signer; closed?: 'withdrawn' | 'declined' }) {
    if (signer.state === 'signed' && signer.signed_at)
        return (
            <span className="text-success-ink">
                ✓ Signed “{signer.signed_name}”, {when(signer.signed_at)}
            </span>
        );
    if (signer.state === 'declined')
        return (
            <span className="text-danger-ink">
                Declined{signer.decline_reason ? `: “${signer.decline_reason}”` : ''}
            </span>
        );
    if (closed)
        return (
            <span className="text-ink-3">
                Not needed: {closed === 'withdrawn' ? 'the request was withdrawn' : 'someone declined'}
            </span>
        );
    if (signer.state === 'viewed') return <span className="text-ink-2">Opened, not signed yet</span>;
    return <span className="text-ink-3">Waiting</span>;
}

function Reminder({
    signer,
    action,
    mine,
    canMove,
}: {
    signer: Signer;
    action: string;
    mine: boolean;
    canMove: boolean;
}) {
    if (signer.state === 'signed' || signer.state === 'declined') return null;

    return (
        <span className="block text-xs text-ink-3">
            {signer.reminded_at && <>Reminded {when(signer.reminded_at)}</>}
            {!mine && canMove && <ChangeEmail signer={signer} action={action.replace(/\/reminders$/, '/emails')} />}
            {signer.can_remind && (
                <Form action={action} method="post" options={{ preserveScroll: true }} className="inline">
                    {({ processing }) => (
                        <TextButton
                            type="submit"
                            disabled={processing}
                            title="Email them a fresh link (it replaces the earlier one)"
                            className="ml-2"
                        >
                            {signer.reminded_at ? 'Remind again' : 'Send a reminder'}
                        </TextButton>
                    )}
                </Form>
            )}
        </span>
    );
}

/**
 * (ai) Fixes a mistyped address: the fresh link goes to the new one, never to the sender, so nobody else can sign in
 * this person's name.
 */
function ChangeEmail({ signer, action }: { signer: Signer; action: string }) {
    const [open, setOpen] = useState(false);
    const id = useId();
    useSwapFocus(open, `${id}-opener`, `${id}-form`);
    if (!open) {
        return (
            <TextButton id={`${id}-opener`} onClick={() => setOpen(true)} className="ml-2">
                Change email
            </TextButton>
        );
    }

    return (
        <Form
            action={action}
            method="post"
            options={{ preserveScroll: true }}
            onSuccess={() => setOpen(false)}
            id={`${id}-form`}
            className="mt-1 flex flex-wrap items-center justify-end gap-2"
        >
            {({ errors, processing }) => (
                <>
                    <TextField
                        label={`New email for ${signer.name}`}
                        labelHidden
                        className="w-56"
                        type="email"
                        name="email"
                        required
                        defaultValue={signer.email ?? ''}
                    />
                    <Button type="submit" processing={processing}>
                        Send to this address
                    </Button>
                    <TextButton onClick={() => setOpen(false)}>Cancel</TextButton>
                    {errors.email && <span className="w-full text-right text-danger-ink">{errors.email}</span>}
                </>
            )}
        </Form>
    );
}
