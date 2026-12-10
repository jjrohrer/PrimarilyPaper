import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import { Badge, BlankFields, Button, Card, LinkButton, Page, TextButton, TextField } from '../../../ui';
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
            parties: {
                party: string;
                organization: string | null;
                person: boolean;
                notice_address: string | null;
                notice_on_cover: boolean;
            }[];
            unfilled: string[];
            /** (ai) Who a reviewer said will sign for their side: their row starts from it. */
            named_signer: { name: string; email: string; title: string | null; organization: string | null } | null;
        } | null;
        unpublished_drafts: boolean;
        requests: SignatureRequest[];
        log: { entries: LogEntry[]; intact: boolean };
    };
    me: { name: string; email: string };
}

const requestBadge: Record<
    RequestState,
    { tone: 'neutral' | 'info' | 'success' | 'concern' | 'blocker'; label: string }
> = {
    open: { tone: 'info', label: 'Out for signature' },
    completed: { tone: 'success', label: 'Signed' },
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
            <div className="mb-6 max-w-2xl space-y-1 text-sm text-ink-2">
                <p>
                    {signedAll ? (
                        <>
                            Version {signedAll.version} is signed by all parties. Signed copies were emailed to every
                            signer.
                        </>
                    ) : (
                        <>
                            Signers receive an email link; no account required. Automatic reminders every 3 days (max
                            3).
                        </>
                    )}
                </p>
                {/* (ai) Links on their own line, so a wrap can't strand one at the end of the sentence. */}
                <p>
                    <Link href={`/agreements/${id}/edit`} className="underline">
                        Editor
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
                                Request counterparty review
                            </Link>
                        </>
                    )}
                </p>
            </div>

            <div className="space-y-6">
                {open && <RequestCard agreement={id} request={open} me={me} />}

                {!sendable && (
                    <Card title="No published version">
                        <p className="text-sm text-ink-2">
                            Only a published version can be sent for signature.{' '}
                            <Link href={`/agreements/${id}/versions`} className="underline">
                                Publish a version
                            </Link>
                        </p>
                    </Card>
                )}
                {sendable && !open && freshVersion && signedBefore && (
                    <p className="rounded-md bg-warning-soft px-4 py-3 text-sm text-warning-ink ring-1 ring-warning-line">
                        Version {signedBefore.version} is signed. It remains in effect until version {sendable.version}{' '}
                        is signed by all parties.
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
    // (ai) The reviewer's side: the party whose organization matches theirs, else the other party than the sender's.
    const namedOrg = sendable.named_signer?.organization?.toLowerCase();
    const matched = sendable.parties.findIndex(
        (party, index) => index > 0 && !!namedOrg && !!party.organization?.toLowerCase().includes(namedOrg),
    );
    const namedRow = sendable.named_signer ? (matched > 0 ? matched : 1) : -1;
    const [blankOk, setBlankOk] = useState(false);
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
                  const named = index === namedRow ? sendable.named_signer : null;
                  return {
                      key: index,
                      party: party.party,
                      organization: person ? '' : (party.organization ?? ''),
                      name: index === 0 ? me.name : (named?.name ?? (person ? (party.organization ?? '') : '')),
                      email: index === 0 ? me.email : (named?.email ?? ''),
                      title: named?.title ?? '',
                      notice_address: party.notice_address ?? '',
                  };
              }),
    );
    const change = (key: number, patch: Partial<Row>) =>
        setRows((current) => current.map((row) => (row.key === key ? { ...row, ...patch } : row)));

    return (
        <Card title={`Send version ${sendable.version} for signature`}>
            {unpublishedDrafts && (
                <p className="mb-3 rounded-md bg-warning-soft px-3 py-2 text-sm text-warning-ink ring-1 ring-warning-line">
                    Drafts made after version {sendable.version} are not included.{' '}
                    <Link href={`/agreements/${agreement}/versions`} className="underline">
                        Publish a new version
                    </Link>
                </p>
            )}
            <Form action={`/agreements/${agreement}/signatures`} method="post" className="space-y-4">
                {({ errors, processing }) => (
                    <>
                        {rows.map((row, index) => (
                            <fieldset
                                key={row.key}
                                className="relative grid gap-3 rounded-md border border-line-soft p-3 sm:grid-cols-2"
                            >
                                <legend className="px-1 text-sm font-semibold">Signer {index + 1}</legend>
                                {/* (ai) Outside the legend, so the group is just "Signer 2" (A11Y-16). */}
                                {rows.length > 1 && (
                                    <TextButton
                                        tone="danger"
                                        onClick={() => setRows((current) => current.filter((each) => each !== row))}
                                        className="absolute -top-2.5 right-3 bg-surface px-1 text-xs"
                                    >
                                        Remove<span className="sr-only"> signer {index + 1}</span>
                                    </TextButton>
                                )}
                                <TextField
                                    label="Party"
                                    name={`signers[${index}][party]`}
                                    value={row.party}
                                    onChange={(event) => change(row.key, { party: event.target.value })}
                                    error={errors[`signers.${index}.party`]}
                                    required
                                />
                                <TextField
                                    label="Organization (leave blank for individuals)"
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
                                    label="Title"
                                    name={`signers[${index}][title]`}
                                    value={row.title}
                                    onChange={(event) => change(row.key, { title: event.target.value })}
                                    error={errors[`signers.${index}.title`]}
                                    autoComplete="off"
                                />
                                {sendable.parties.some(
                                    (party) => party.party === row.party && party.notice_on_cover,
                                ) ? (
                                    <div className="text-sm">
                                        <span className="font-medium text-ink-2">Address for notices</span>
                                        <p className="mt-1 text-ink-2">
                                            {row.notice_address ? (
                                                <>
                                                    {row.notice_address}{' '}
                                                    <span className="text-ink-3">(from the Cover Page)</span>
                                                </>
                                            ) : (
                                                'Blank on the Cover Page'
                                            )}
                                        </p>
                                        <input
                                            type="hidden"
                                            name={`signers[${index}][notice_address]`}
                                            value={row.notice_address}
                                        />
                                    </div>
                                ) : (
                                    <TextField
                                        label="Address for notices (optional)"
                                        name={`signers[${index}][notice_address]`}
                                        value={row.notice_address}
                                        onChange={(event) => change(row.key, { notice_address: event.target.value })}
                                        error={errors[`signers.${index}.notice_address`]}
                                        autoComplete="off"
                                    />
                                )}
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
                            <TextButton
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
                                className="text-sm"
                            >
                                + Add a signer
                            </TextButton>
                        )}
                        {sendable.unfilled.length > 0 && (
                            <BlankFields
                                fields={sendable.unfilled}
                                confirmed={blankOk}
                                onConfirm={setBlankOk}
                                action="send"
                            />
                        )}
                        <div className="flex flex-wrap items-center justify-between gap-3 border-t border-line-soft pt-4">
                            <p className="font-mono text-xs break-all text-ink-3">sha256 {sendable.content_hash}</p>
                            <Button type="submit" disabled={processing || (sendable.unfilled.length > 0 && !blankOk)}>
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
                    <span className="font-normal text-ink-3">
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
                                <Button type="submit" variant="danger" processing={processing}>
                                    Withdraw
                                    <span className="sr-only"> the request to sign version {request.version}</span>
                                </Button>
                            )}
                        </Form>
                    </span>
                )
            }
        >
            {request.superseded_by && (
                <p className="mb-3 rounded-md bg-warning-soft px-3 py-2 text-sm text-warning-ink ring-1 ring-warning-line">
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
                <p className="font-mono text-xs break-all text-ink-3">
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
                    <Badge tone={log.intact ? 'success' : 'blocker'}>
                        {log.intact ? 'Integrity verified' : 'Integrity check failed'}
                    </Badge>
                </span>
            }
        >
            <p className="mb-3 text-sm text-ink-2">
                Each record includes the SHA-256 of the previous record, so a removed or altered record breaks the
                chain.
            </p>
            <ol className="divide-y divide-line-soft">
                {log.entries.map((entry) => (
                    <li key={entry.request_id} className="py-2 text-sm">
                        <span className="flex flex-wrap items-baseline justify-between gap-x-4">
                            <span>
                                <span className="font-medium">Record {entry.number}</span> · version {entry.version}
                                {entry.completed_at && <>, signed by everyone {when(entry.completed_at)}</>}
                            </span>
                            <a
                                href={`/agreements/${agreement}/signatures/${entry.request_id}/files/record`}
                                className="text-ink-2 underline hover:text-ink"
                            >
                                Download record
                            </a>
                        </span>
                        <span className="block font-mono text-xs break-all text-ink-3">sha256 {entry.record_hash}</span>
                        <span className="block font-mono text-xs break-all text-ink-3">
                            {entry.previous_record_hash ? `previous ${entry.previous_record_hash}` : 'first record'}
                        </span>
                        {entry.problem && <span className="block text-danger-ink">{entry.problem}</span>}
                    </li>
                ))}
            </ol>
        </Card>
    );
}
