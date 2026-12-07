import { Form, Link } from '@inertiajs/react';

import { Badge, Button, Card, Page, TextArea, TextField } from '../../../ui';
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
}

interface Props {
    review: {
        id: string;
        title: string;
        sendable: string | null;
        invitations: Invitation[];
    };
}

/**
 * (ai) Counterparty review: before anyone signs, the other side reads the published version through their own link
 * and proposes changes or says it's ready to sign. Their proposals land on the Suggestions page to accept or reject.
 */
export default function Index({ review }: Props) {
    const { id, title, sendable, invitations } = review;

    return (
        <Page eyebrow="Counterparty review" title={title}>
            <p className="mb-6 max-w-2xl text-sm text-stone-600">
                Ask the other side to review before anyone signs. They read the published version through their own link
                (no account needed) and propose changes, each with a reason, or say it&apos;s ready to sign. Their
                proposals arrive on{' '}
                <Link href={`/agreements/${id}/suggestions`} className="underline">
                    Suggestions
                </Link>{' '}
                for you to accept or reject; nothing changes until you do. Then publish and{' '}
                <Link href={`/agreements/${id}/signatures`} className="underline">
                    send for signature
                </Link>
                .
            </p>

            <div className="space-y-6">
                {sendable ? (
                    <Card title={`Ask the other side to review version ${sendable}`}>
                        <Form
                            action={`/agreements/${id}/review-invitations`}
                            method="post"
                            resetOnSuccess
                            options={{ preserveScroll: true }}
                            className="space-y-4"
                        >
                            {({ errors, processing }) => (
                                <>
                                    <div className="grid gap-3 sm:grid-cols-2">
                                        <TextField
                                            label="Name"
                                            name="name"
                                            error={errors.name}
                                            autoComplete="off"
                                            required
                                        />
                                        <TextField
                                            label="Email"
                                            type="email"
                                            name="email"
                                            error={errors.email}
                                            autoComplete="off"
                                            required
                                        />
                                        <TextField
                                            label="Organization (optional)"
                                            name="organization"
                                            error={errors.organization}
                                            autoComplete="off"
                                        />
                                    </div>
                                    <TextArea
                                        label="A note for them (optional; it goes in the email)"
                                        name="message"
                                        rows={3}
                                        error={errors.message}
                                    />
                                    <div className="flex justify-end">
                                        <Button type="submit" disabled={processing}>
                                            Send for review
                                        </Button>
                                    </div>
                                </>
                            )}
                        </Form>
                    </Card>
                ) : (
                    <Card title="Nothing to review yet">
                        <p className="text-sm text-stone-600">
                            The other side reviews a fixed, published version.{' '}
                            <Link href={`/agreements/${id}/versions`} className="underline">
                                Publish a version
                            </Link>{' '}
                            first.
                        </p>
                    </Card>
                )}

                {invitations.length > 0 && (
                    <Card title="Sent for review">
                        <ul className="divide-y divide-stone-200">
                            {invitations.map((invitation) => (
                                <InvitationRow key={invitation.id} agreement={id} invitation={invitation} />
                            ))}
                        </ul>
                    </Card>
                )}
            </div>
        </Page>
    );
}

function InvitationRow({ agreement, invitation }: { agreement: string; invitation: Invitation }) {
    const answered = invitation.responded_at !== null;

    return (
        <li className="space-y-1 py-3 text-sm">
            <div className="flex flex-wrap items-center gap-2">
                <span className="font-medium">
                    {invitation.name}
                    {invitation.organization && ` (${invitation.organization})`}
                </span>
                <span className="text-stone-500">{invitation.email}</span>
                <Status invitation={invitation} />
            </div>
            <p className="text-stone-500">
                Version {invitation.version}, sent by {invitation.invited_by} {when(invitation.sent_at)}
                {invitation.viewed_at && ` · opened ${when(invitation.viewed_at)}`}
                {invitation.responded_at && ` · answered ${when(invitation.responded_at)}`}
            </p>
            {invitation.response && (
                <p className="border-l-2 border-stone-300 pl-3 text-stone-700">{invitation.response}</p>
            )}
            {answered && invitation.proposals > 0 && (
                <Link href={`/agreements/${agreement}/suggestions`} className="underline">
                    Review their proposals
                </Link>
            )}
        </li>
    );
}

function Status({ invitation }: { invitation: Invitation }) {
    if (invitation.responded_at && invitation.proposals > 0) {
        return (
            <Badge tone="concern">
                Proposed {invitation.proposals} change{invitation.proposals === 1 ? '' : 's'}
            </Badge>
        );
    }
    if (invitation.responded_at && invitation.ready_to_sign) return <Badge tone="info">✓ Ready to sign</Badge>;
    if (invitation.viewed_at) return <Badge>Reading</Badge>;
    return <Badge>Not opened yet</Badge>;
}
