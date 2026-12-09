import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import { Badge, Button, Card, LinkButton, Page, TextField } from '../../../ui';
import { SignerList, when, type Signer } from '../../../signing/SignerList';

type RequestState = 'open' | 'completed' | 'declined' | 'cancelled';
interface SignatureRequest {
    id: string;
    version: string;
    content_hash: string;
    sent_by: string;
    /** (ai) The viewer sent it: only they may change where a signer's link goes. */
    sent_by_me: boolean;
    sent_at: string;
    state: RequestState;
    completed_at: string | null;
    superseded_by: string | null;
    /** (ai) The viewer's own unsigned row on this open request, signable right here. */
    mine: string | null;
    record_number: number | null;
    record_hash: string | null;
    signers: Signer[];
}

interface LogEntry {
    request_id: string;
    number: number;
    version: string;
    completed_at: string | null;
    record_hash: string;
    previous_record_hash: string | null;
    problem: string | null;
}

interface Props {
    signing: {
        id: string;
        title: string;
        sendable: {
            version: string;
            content_hash: string;
            parties: { party: string; organization: string | null; person: boolean }[];
            unfilled: string[];
        } | null;
        unpublished_drafts: boolean;
        requests: SignatureRequest[];
        log: { entries: LogEntry[]; intact: boolean };
    };
    me: { name: string; email: string };
}

const requestBadge: Record<RequestState, { tone: 'neutral' | 'info' | 'concern' | 'blocker'; label: string }> = {
    open: { tone: 'info', label: 'Out for signature' },
    completed: { tone: 'neutral', label: '✓ Signed by everyone' },
    declined: { tone: 'blocker', label: 'Declined' },
    cancelled: { tone: 'neutral', label: 'Withdrawn' },
};

/**
 * (ai) Sending an agreement for signature. Only a published version goes out, pinned by its SHA-256, so drafts made
 * afterwards don't change what people sign. Each signer gets their own emailed link and needs no account.
 */
export default function Index({ signing, me }: Props) {
    const { id, title, sendable, unpublished_drafts, requests, log } = signing;
    const open = requests.find((request) => request.state === 'open');
    // (ai) Once this version has gone out, the send form folds away under the status: a usability test found a
    // founder about to send a signed agreement again. A newer published version opens it again.
    const signedAll = !open ? requests.find((request) => request.state === 'completed') : undefined;
    const signedBefore = requests.find((request) => request.state === 'completed');
    const freshVersion = !requests.some((request) => request.version === sendable?.version);
    const [sendingAgain, setSendingAgain] = useState(false);
    // (ai) The newest withdrawn or declined request for this version: sending again starts from its signers.
    const unfinished = requests.find(
        (request) =>
            request.version === sendable?.version && (request.state === 'cancelled' || request.state === 'declined'),
    );

    return (
        <Page eyebrow="Signatures" title={title}>
            <p className="mb-6 max-w-2xl text-sm text-stone-600">
                {signedAll ? (
                    <>
                        Everyone has signed version {signedAll.version}. The signed copy, its printout and the signed
                        files are below, and every signer has them by email.{' '}
                    </>
                ) : (
                    <>
                        Send the published version for signature. Each signer gets a link by email, reads the exact text
                        with its fingerprint, and signs by typing their name; no account needed. Anyone who hasn&apos;t
                        signed after 3 days gets a reminder (up to 3), and you can remind them yourself once a day. When
                        everyone has signed, they all get the signed text.{' '}
                    </>
                )}
                <Link href={`/agreements/${id}/edit`} className="underline">
                    Edit the agreement
                </Link>{' '}
                ·{' '}
                <Link href={`/agreements/${id}/versions`} className="underline">
                    Versions
                </Link>
                {/* (ai) Once the newest version is signed there's nothing left to review before signing. */}
                {!(signedAll && !freshVersion) && (
                    <>
                        {' '}
                        ·{' '}
                        <Link href={`/agreements/${id}/review-invitations`} className="underline">
                            Ask the other side to review first
                        </Link>
                    </>
                )}
            </p>

            <div className="space-y-6">
                {open && <RequestCard agreement={id} request={open} me={me} />}

                {!sendable && (
                    <Card title="Nothing to sign yet">
                        <p className="text-sm text-stone-600">
                            Only a published version can be signed, so that everyone signs the same fixed text.{' '}
                            <Link href={`/agreements/${id}/versions`} className="underline">
                                Publish a version
                            </Link>{' '}
                            first.
                        </p>
                    </Card>
                )}
                {sendable && !open && freshVersion && signedBefore && (
                    <p className="rounded-md bg-amber-50 px-4 py-3 text-sm text-amber-950 ring-1 ring-amber-300">
                        Everyone signed version {signedBefore.version}. Sending {sendable.version} asks them all to sign
                        it as the new agreement: {signedBefore.version} stays in force until everyone signs{' '}
                        {sendable.version}, and stays if they don&apos;t.
                    </p>
                )}
                {sendable && !open && freshVersion && (
                    <SendForm agreement={id} sendable={sendable} unpublishedDrafts={unpublished_drafts} me={me} />
                )}

                {requests
                    .filter((request) => request !== open)
                    .map((request) => (
                        <RequestCard key={request.id} agreement={id} request={request} me={me} />
                    ))}

                {sendable &&
                    !open &&
                    !freshVersion &&
                    (sendingAgain ? (
                        <SendForm
                            agreement={id}
                            sendable={sendable}
                            unpublishedDrafts={unpublished_drafts}
                            me={me}
                            from={unfinished}
                        />
                    ) : (
                        <Button type="button" variant="secondary" onClick={() => setSendingAgain(true)}>
                            {unfinished
                                ? `Send version ${sendable.version} again…`
                                : `Send version ${sendable.version} to someone else…`}
                        </Button>
                    ))}

                {log.entries.length > 0 && <SigningLog agreement={id} log={log} />}
            </div>
        </Page>
    );
}

interface Row {
    key: number;
    party: string;
    organization: string;
    name: string;
    email: string;
    title: string;
    notice_address: string;
}

function SendForm({
    agreement,
    sendable,
    unpublishedDrafts,
    me,
    from,
}: {
    agreement: string;
    sendable: NonNullable<Props['signing']['sendable']>;
    unpublishedDrafts: boolean;
    me: Props['me'];
    /** (ai) A withdrawn or declined request to start from: same people, titles and notice addresses. */
    from?: SignatureRequest;
}) {
    const [rows, setRows] = useState<Row[]>(() =>
        from && from.signers.length > 0
            ? from.signers.map((signer, index) => ({
                  key: index,
                  party: signer.party,
                  organization: signer.organization ?? '',
                  name: signer.name,
                  email: signer.email ?? '',
                  title: signer.title ?? '',
                  notice_address: signer.notice_address ?? '',
              }))
            : sendable.parties.map((party, index) => {
                  // (ai) A Cover Page party can be a person ("Sam Ortiz"), not a company: then it's their name, and
                  // there's no company to sign for.
                  const person = party.person && party.organization !== null;
                  return {
                      key: index,
                      party: party.party,
                      organization: person ? '' : (party.organization ?? ''),
                      name: index === 0 ? me.name : person ? (party.organization ?? '') : '',
                      email: index === 0 ? me.email : '',
                      title: '',
                      notice_address: '',
                  };
              }),
    );
    const change = (key: number, patch: Partial<Row>) =>
        setRows((current) => current.map((row) => (row.key === key ? { ...row, ...patch } : row)));

    return (
        <Card title={`Send version ${sendable.version} for signature`}>
            {unpublishedDrafts && (
                <p className="mb-3 rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-900 ring-1 ring-amber-300">
                    There are drafts since version {sendable.version}; they won&apos;t be included.{' '}
                    <Link href={`/agreements/${agreement}/versions`} className="underline">
                        Publish them first
                    </Link>{' '}
                    to send them.
                </p>
            )}
            {sendable.unfilled.length > 0 && (
                <p className="mb-3 rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-900 ring-1 ring-amber-300">
                    The Cover Page in version {sendable.version} leaves{' '}
                    {sendable.unfilled.length === 1 ? 'a field' : 'fields'} blank: {sendable.unfilled.join(', ')}. You
                    can still send it.
                </p>
            )}
            <Form action={`/agreements/${agreement}/signatures`} method="post" className="space-y-4">
                {({ errors, processing }) => (
                    <>
                        {rows.map((row, index) => (
                            <fieldset
                                key={row.key}
                                className="grid gap-3 rounded-md border border-stone-200 p-3 sm:grid-cols-2"
                            >
                                <legend className="flex items-center gap-2 px-1 text-sm font-semibold">
                                    Signer {index + 1}
                                    {rows.length > 1 && (
                                        <button
                                            type="button"
                                            onClick={() => setRows((current) => current.filter((each) => each !== row))}
                                            className="text-xs font-normal text-stone-500 underline hover:text-red-700"
                                        >
                                            Remove
                                        </button>
                                    )}
                                </legend>
                                <TextField
                                    label="Their side (as named in the agreement)"
                                    name={`signers[${index}][party]`}
                                    value={row.party}
                                    onChange={(event) => change(row.key, { party: event.target.value })}
                                    error={errors[`signers.${index}.party`]}
                                    required
                                />
                                <TextField
                                    label="Company they sign for (empty for an individual)"
                                    name={`signers[${index}][organization]`}
                                    value={row.organization}
                                    onChange={(event) => change(row.key, { organization: event.target.value })}
                                    error={errors[`signers.${index}.organization`]}
                                />
                                <TextField
                                    label="Name"
                                    name={`signers[${index}][name]`}
                                    value={row.name}
                                    onChange={(event) => change(row.key, { name: event.target.value })}
                                    error={errors[`signers.${index}.name`]}
                                    autoComplete="off"
                                    required
                                />
                                <TextField
                                    label="Title, if signing for a company (e.g. CEO)"
                                    name={`signers[${index}][title]`}
                                    value={row.title}
                                    onChange={(event) => change(row.key, { title: event.target.value })}
                                    error={errors[`signers.${index}.title`]}
                                    autoComplete="off"
                                />
                                <TextField
                                    label="Address for notices (optional)"
                                    name={`signers[${index}][notice_address]`}
                                    value={row.notice_address}
                                    onChange={(event) => change(row.key, { notice_address: event.target.value })}
                                    error={errors[`signers.${index}.notice_address`]}
                                    autoComplete="off"
                                />
                                <TextField
                                    label="Email"
                                    type="email"
                                    name={`signers[${index}][email]`}
                                    value={row.email}
                                    onChange={(event) => change(row.key, { email: event.target.value })}
                                    error={errors[`signers.${index}.email`]}
                                    autoComplete="off"
                                    required
                                />
                            </fieldset>
                        ))}
                        {rows.length < 6 && (
                            <button
                                type="button"
                                onClick={() =>
                                    setRows((current) => [
                                        ...current,
                                        {
                                            key: Math.max(-1, ...current.map((row) => row.key)) + 1,
                                            party: current[current.length - 1]?.party ?? '',
                                            organization: current[current.length - 1]?.organization ?? '',
                                            name: '',
                                            email: '',
                                            title: '',
                                            notice_address: '',
                                        },
                                    ])
                                }
                                className="text-sm text-stone-600 underline hover:text-stone-900"
                            >
                                + Add a signer
                            </button>
                        )}
                        <div className="flex flex-wrap items-center justify-between gap-3 border-t border-stone-200 pt-4">
                            <p className="font-mono text-xs break-all text-stone-500">sha256 {sendable.content_hash}</p>
                            <Button type="submit" disabled={processing}>
                                Send for signature
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        </Card>
    );
}

function RequestCard({ agreement, request, me }: { agreement: string; request: SignatureRequest; me: Props['me'] }) {
    const badge = requestBadge[request.state];
    const signed = request.signers.filter((signer) => signer.state === 'signed').length;

    return (
        <Card
            muted={request.state === 'cancelled'}
            title={
                <span className="flex flex-wrap items-center gap-2">
                    Version {request.version}
                    <Badge tone={badge.tone}>{badge.label}</Badge>
                    <span className="font-normal text-stone-500">
                        sent by {request.sent_by}, {when(request.sent_at)} · {signed} of {request.signers.length} signed
                    </span>
                </span>
            }
            action={
                request.state === 'open' && (
                    <span className="flex flex-wrap items-center gap-2">
                        {request.mine && <LinkButton href={`/signatures/${request.mine}`}>Sign now</LinkButton>}
                        <Form
                            action={`/agreements/${agreement}/signatures/${request.id}`}
                            method="delete"
                            options={{ preserveScroll: true }}
                        >
                            {({ processing }) => (
                                <Button type="submit" variant="danger" disabled={processing}>
                                    Withdraw
                                </Button>
                            )}
                        </Form>
                    </span>
                )
            }
        >
            {request.superseded_by && (
                <p className="mb-3 rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-900 ring-1 ring-amber-300">
                    Version {request.superseded_by} has been published since. This request is still for version{' '}
                    {request.version}; withdraw it and send again to have {request.superseded_by} signed instead.
                </p>
            )}
            <SignerList
                signers={request.signers}
                viewerEmail={me.email}
                canMove={request.sent_by_me}
                closed={
                    request.state === 'cancelled' ? 'withdrawn' : request.state === 'declined' ? 'declined' : undefined
                }
                remindAt={
                    request.state === 'open'
                        ? (signer) => `/agreements/${agreement}/signatures/${request.id}/signers/${signer}/reminders`
                        : undefined
                }
            />
            <div className="mt-3 flex flex-wrap items-center justify-between gap-3">
                <p className="font-mono text-xs break-all text-stone-500">
                    sha256 {request.content_hash}
                    {request.record_number && (
                        <span className="font-sans"> · record {request.record_number} in the signing log</span>
                    )}
                </p>
                <Link href={`/agreements/${agreement}/signatures/${request.id}`} className="text-sm underline">
                    {request.state === 'completed' ? 'Signed copy and files' : 'View with signatures'}
                </Link>
            </div>
        </Card>
    );
}

/**
 * (ai) The agreement's signing log: each completed request's signature record, in order. Every record names the
 * SHA-256 of the one before it, and everyone who signed was emailed theirs, so a dropped or rewritten record breaks
 * a link anyone holding a copy can check with `shasum -a 256`.
 */
function SigningLog({ agreement, log }: { agreement: string; log: Props['signing']['log'] }) {
    return (
        <Card
            title={
                <span className="flex flex-wrap items-center gap-2">
                    Signing log
                    <Badge tone={log.intact ? 'neutral' : 'blocker'}>
                        {log.intact ? '✓ Every record checks out' : 'A record doesn’t check out'}
                    </Badge>
                </span>
            }
        >
            <p className="mb-3 text-sm text-stone-600">
                Each signature record names the SHA-256 of the one before it, and every signer was emailed theirs. So a
                record can&apos;t be dropped or changed without it showing here, and in the copies people keep.
            </p>
            <ol className="divide-y divide-stone-200">
                {log.entries.map((entry) => (
                    <li key={entry.request_id} className="py-2 text-sm">
                        <span className="flex flex-wrap items-baseline justify-between gap-x-4">
                            <span>
                                <span className="font-medium">Record {entry.number}</span> · version {entry.version}
                                {entry.completed_at && <>, signed by everyone {when(entry.completed_at)}</>}
                            </span>
                            <a
                                href={`/agreements/${agreement}/signatures/${entry.request_id}/files/record`}
                                className="text-stone-600 underline hover:text-stone-900"
                            >
                                Download record
                            </a>
                        </span>
                        <span className="block font-mono text-xs break-all text-stone-500">
                            sha256 {entry.record_hash}
                        </span>
                        <span className="block font-mono text-xs break-all text-stone-400">
                            previous {entry.previous_record_hash ?? 'none (first record)'}
                        </span>
                        {entry.problem && <span className="block text-red-700">{entry.problem}</span>}
                    </li>
                ))}
            </ol>
        </Card>
    );
}
