import { Form, Link, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { Badge, Button, Card, CopyBox, Page, RadioCard, TextArea, TextButton, TextField } from '../../../ui';
import { Decisions, type Decision } from '../../../counterparty/Decisions';
import { when } from '../../../signing/SignerList';

interface Invitation {
    id: string;
    name: string;
    email: string;
    organization: string | null;
    version: string;
    invited_by: string;
    sent_at: string;
    viewed_at: string | null;
    responded_at: string | null;
    ready_to_sign: boolean;
    proposals: number;
    response: string | null;
    decisions: Decision[];
    update_sent_at: string | null;
    newer_version: string | null;
    reminded_at: string | null;
    reminders: number;
    can_remind: boolean;
    withdrawn_at: string | null;
    advisor: boolean;
    declined_at: string | null;
    by_link: boolean;
}

interface Props {
    review: {
        id: string;
        title: string;
        sendable: string | null;
        signed_version: string | null;
        invitations: Invitation[];
    };
}

/**
 * (ai) Counterparty review: before anyone signs, the other side reads the published version through their own link
 * and proposes changes or says it's ready to sign. Their proposals land on the Suggestions page to accept or reject.
 * The sender's own advisor (their lawyer) is asked here too: they sign in, see only this agreement, and propose
 * changes, but are never asked whether it's ready to sign or who signs.
 */
export default function Index({ review }: Props) {
    const { id, title, sendable, signed_version, invitations } = review;
    const [advisor, setAdvisor] = useState(false);
    const [byLink, setByLink] = useState(false);
    const linked = !advisor && byLink;
    // (ai) A shared review link is shown once, right after it's made: only its hash is kept.
    const flashed = usePage().flash as { review_link?: unknown };
    const link = typeof flashed?.review_link === 'string' ? flashed.review_link : null;

    return (
        <Page eyebrow="Review" title={title}>
            <p className="mb-6 max-w-2xl text-sm text-ink-2">
                {advisor
                    ? 'Your advisor signs in and sees only this agreement.'
                    : 'The counterparty can propose changes without creating an account.'}{' '}
                Proposals appear under{' '}
                <Link href={`/agreements/${id}/suggestions`} className="underline">
                    Suggestions
                </Link>
                .
            </p>

            <div className="space-y-6">
                {link && (
                    <Card title="Review link">
                        <div className="space-y-2 text-sm">
                            <p className="text-ink-2">
                                Send this link yourself. Anyone who has it can read the agreement and answer, so share
                                it only with your reviewer. It isn&apos;t shown again; to stop it working, withdraw the
                                request.
                            </p>
                            <CopyBox text={link} label="Copy link" name="Review link" />
                        </div>
                    </Card>
                )}
                {sendable && sendable === signed_version ? (
                    <Card title={`Version ${sendable} is signed by all parties`}>
                        <p className="text-sm text-ink-2">
                            To request a review, publish a new version first.{' '}
                            <Link href={`/agreements/${id}/edit`} className="underline">
                                Editor
                            </Link>
                        </p>
                    </Card>
                ) : sendable ? (
                    <Card title={`Request review of version ${sendable}`}>
                        <Form
                            action={`/agreements/${id}/review-invitations`}
                            method="post"
                            resetOnSuccess
                            options={{ preserveScroll: true }}
                            className="space-y-4"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <fieldset className="text-sm">
                                        <legend className="font-medium text-ink-2">Who is reviewing</legend>
                                        <div className="mt-1 grid gap-2 sm:grid-cols-2">
                                            <RadioCard
                                                name="reviewer_kind"
                                                checked={!advisor}
                                                onChange={() => setAdvisor(false)}
                                                title="Counterparty"
                                                hint="Proposes changes or says it's ready to sign. No account needed."
                                            />
                                            <RadioCard
                                                name="reviewer_kind"
                                                checked={advisor}
                                                onChange={() => setAdvisor(true)}
                                                title="Your advisor"
                                                hint="Your lawyer, for example. Proposes changes for you to decide on; signs in to see this agreement only."
                                            />
                                        </div>
                                        {advisor && <input type="hidden" name="advisor" value="1" />}
                                    </fieldset>
                                    {!advisor && (
                                        <fieldset className="text-sm">
                                            <legend className="font-medium text-ink-2">How they get it</legend>
                                            <div className="mt-1 grid gap-2 sm:grid-cols-2">
                                                <RadioCard
                                                    name="delivery_kind"
                                                    checked={!byLink}
                                                    onChange={() => setByLink(false)}
                                                    title="By email"
                                                    hint="We email them the link and send reminders."
                                                />
                                                <RadioCard
                                                    name="delivery_kind"
                                                    checked={byLink}
                                                    onChange={() => setByLink(true)}
                                                    title="Share a link"
                                                    hint="You copy the link and send it however you like. No email address needed."
                                                />
                                            </div>
                                            <input type="hidden" name="delivery" value={linked ? 'link' : 'email'} />
                                        </fieldset>
                                    )}
                                    <div className="grid gap-3 sm:grid-cols-2">
                                        <TextField
                                            label="Name"
                                            name="name"
                                            error={errors.name}
                                            autoComplete="off"
                                            required
                                        />
                                        {!linked && (
                                            <TextField
                                                label="Email"
                                                type="email"
                                                name="email"
                                                error={errors.email}
                                                autoComplete="off"
                                                required
                                            />
                                        )}
                                        {!advisor && (
                                            <TextField
                                                label="Organization (optional)"
                                                name="organization"
                                                error={errors.organization}
                                                autoComplete="off"
                                            />
                                        )}
                                    </div>
                                    <TextArea
                                        label="Message (optional)"
                                        name="message"
                                        rows={3}
                                        error={errors.message}
                                    />
                                    <div className="flex justify-end">
                                        <Button type="submit" disabled={processing}>
                                            {advisor ? 'Ask for advice' : linked ? 'Create link' : 'Send for review'}
                                        </Button>
                                    </div>
                                </>
                            )}
                        </Form>
                    </Card>
                ) : (
                    <Card title="No published version">
                        <p className="text-sm text-ink-2">
                            Only a published version can be sent for review.{' '}
                            <Link href={`/agreements/${id}/versions`} className="underline">
                                Publish a version
                            </Link>
                        </p>
                    </Card>
                )}

                {invitations.length > 0 && (
                    <Card title="Sent for review">
                        <ul className="divide-y divide-line-soft">
                            {invitations.map((invitation) => (
                                <InvitationRow
                                    key={invitation.id}
                                    agreement={id}
                                    invitation={invitation}
                                    closed={invitation.version === signed_version}
                                />
                            ))}
                        </ul>
                    </Card>
                )}
            </div>
        </Page>
    );
}

/** (ai) `closed`: the version under review is signed by all parties, so the request needs no more action. */
function InvitationRow({
    agreement,
    invitation,
    closed,
}: {
    agreement: string;
    invitation: Invitation;
    closed: boolean;
}) {
    return (
        <li className="space-y-1 py-3 text-sm">
            <div className="flex flex-wrap items-center gap-2">
                <span className="font-medium">
                    {invitation.name}
                    {invitation.organization && ` (${invitation.organization})`}
                </span>
                <span className="text-ink-3">{invitation.by_link ? 'Shared by link' : invitation.email}</span>
                {invitation.advisor && <Badge tone="info">Your advisor</Badge>}
                {closed ? <Badge>Closed: signed</Badge> : <Status invitation={invitation} />}
            </div>
            <p className="text-ink-3">
                Requested by {invitation.invited_by} {when(invitation.sent_at)} · reviewing version {invitation.version}
                {invitation.viewed_at && ` · opened ${when(invitation.viewed_at)}`}
                {invitation.responded_at && ` · answered ${when(invitation.responded_at)}`}
                {invitation.update_sent_at &&
                    ` · ${invitation.by_link ? 'updated' : 'update sent'} ${when(invitation.update_sent_at)}`}
                {invitation.reminded_at &&
                    ` · reminded ${when(invitation.reminded_at)}${invitation.reminders > 1 ? ` (${invitation.reminders} reminders)` : ''}`}
                {invitation.withdrawn_at &&
                    ` · ${invitation.advisor ? 'removed' : 'withdrawn'} ${when(invitation.withdrawn_at)}`}
            </p>
            {invitation.response && <p className="border-l-2 border-line pl-3 text-ink-2">{invitation.response}</p>}
            {invitation.decisions.length > 0 && (
                <div className="space-y-2 pt-1">
                    <Decisions decisions={invitation.decisions} />
                    {invitation.decisions.some((decision) => decision.status === 'open') && (
                        <Link href={`/agreements/${agreement}/suggestions`} className="underline">
                            Review their proposals
                        </Link>
                    )}
                </div>
            )}
            {!closed && !invitation.withdrawn_at && (invitation.decisions.length > 0 || invitation.newer_version) && (
                <Update agreement={agreement} invitation={invitation} />
            )}
            {!closed && !invitation.withdrawn_at && <Actions agreement={agreement} invitation={invitation} />}
        </li>
    );
}

function Status({ invitation }: { invitation: Invitation }) {
    if (invitation.withdrawn_at) return <Badge>{invitation.advisor ? 'Removed' : 'Withdrawn'}</Badge>;
    if (invitation.responded_at && invitation.proposals > 0) {
        return (
            <Badge tone="concern">
                Proposed {invitation.proposals} change{invitation.proposals === 1 ? '' : 's'}
            </Badge>
        );
    }
    if (invitation.declined_at) return <Badge tone="concern">Won&apos;t proceed</Badge>;
    if (invitation.responded_at && invitation.advisor) return <Badge>Answered with a note</Badge>;
    if (invitation.responded_at && invitation.ready_to_sign) {
        // (ai) An answer on a superseded version never reads as approval of the current one.
        return invitation.newer_version ? (
            <Badge tone="concern">
                Ready to sign version {invitation.version} ({invitation.newer_version} is current)
            </Badge>
        ) : (
            <Badge tone="info">✓ Ready to sign</Badge>
        );
    }
    if (invitation.viewed_at) return <Badge>Reading</Badge>;
    return <Badge>Not opened yet</Badge>;
}

/**
 * (ai) Emails the other side what was decided on their proposals, with a fresh link; when a newer version has been
 * published, the link moves to it so they can review it again.
 */
function Update({ agreement, invitation }: { agreement: string; invitation: Invitation }) {
    const open = invitation.decisions.filter((decision) => decision.status === 'open').length;

    return (
        <Form
            action={`/agreements/${agreement}/review-invitations/${invitation.id}/updates`}
            method="post"
            resetOnSuccess
            options={{ preserveScroll: true }}
            className="mt-2 space-y-2 rounded-md bg-surface-muted p-3"
        >
            {({ errors, processing }) => (
                <>
                    <p className="text-ink-2">
                        {invitation.by_link
                            ? invitation.newer_version
                                ? `Show ${invitation.name} what you decided on their review page, and move their link to version ${invitation.newer_version}. Nothing is emailed; let them know yourself.`
                                : `Show ${invitation.name} what you decided on their review page. Nothing is emailed; let them know yourself.`
                            : invitation.newer_version
                              ? `Tell ${invitation.name} what you decided, and send them version ${invitation.newer_version} to review.`
                              : `Tell ${invitation.name} what you decided.`}
                        {open > 0 &&
                            !invitation.by_link &&
                            ` ${open} of their proposals ${open === 1 ? 'is' : 'are'} still open; the email says so.`}
                    </p>
                    <TextArea label="A note for them (optional)" name="note" rows={2} error={errors.note} />
                    <div className="flex justify-end">
                        <Button type="submit" variant="secondary" disabled={processing}>
                            {invitation.by_link ? 'Update their review page' : 'Send them an update'}
                        </Button>
                    </div>
                </>
            )}
        </Form>
    );
}

/**
 * (ai) Remind someone who hasn't answered (a fresh link, once a day at most), or withdraw the invitation so their link
 * stops opening the agreement. Withdrawing asks for an optional note and confirmation first.
 */
function Actions({ agreement, invitation }: { agreement: string; invitation: Invitation }) {
    const [withdrawing, setWithdrawing] = useState(false);
    const base = `/agreements/${agreement}/review-invitations/${invitation.id}`;

    if (withdrawing) {
        return (
            <Form
                action={`${base}/withdrawals`}
                method="post"
                options={{ preserveScroll: true }}
                onSuccess={() => setWithdrawing(false)}
                className="mt-2 space-y-2 rounded-md bg-danger-soft p-3 ring-1 ring-danger-line"
            >
                {({ errors, processing }) => (
                    <>
                        <p className="text-ink-2">
                            {invitation.advisor
                                ? `Remove ${invitation.name} as your advisor? They will no longer be able to open this agreement, and they'll get an email saying so.`
                                : invitation.by_link
                                  ? `Withdraw this request? ${invitation.name}'s link will stop opening the agreement.`
                                  : `Withdraw this request? ${invitation.name}'s link will stop opening the agreement, and they'll get an email saying so.`}{' '}
                            Anything they already proposed stays on Suggestions.
                        </p>
                        {!invitation.by_link && (
                            <TextArea label="A note for them (optional)" name="note" rows={2} error={errors.note} />
                        )}
                        <div className="flex justify-end gap-2">
                            <Button type="button" variant="secondary" onClick={() => setWithdrawing(false)}>
                                Keep it
                            </Button>
                            <Button type="submit" variant="danger" disabled={processing}>
                                {invitation.advisor ? 'Remove' : 'Withdraw'}
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        );
    }

    return (
        <div className="flex flex-wrap gap-3 pt-1 text-xs text-ink-3">
            {invitation.can_remind && (
                <Form action={`${base}/reminders`} method="post" options={{ preserveScroll: true }}>
                    {({ processing }) => (
                        <TextButton
                            type="submit"
                            disabled={processing}
                            title="Email them a fresh link (it replaces the earlier one)"
                        >
                            {invitation.reminded_at ? 'Remind again' : 'Send a reminder'}
                        </TextButton>
                    )}
                </Form>
            )}
            <TextButton onClick={() => setWithdrawing(true)}>
                {invitation.advisor ? 'Remove advisor' : 'Withdraw'}
            </TextButton>
        </div>
    );
}
