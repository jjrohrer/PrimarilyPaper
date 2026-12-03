import { Form, Link, router, usePage } from '@inertiajs/react';

import { Badge, Button, Card, Page, Table, TextField } from '../../../ui';
import type { SharedProps, Team } from '../../../ui';

interface Member {
    user_id: number;
    name: string;
    email: string;
    role: 'owner' | 'member';
}

interface Invitation {
    id: string;
    email: string;
    role: 'owner' | 'member';
}

export default function TeamShow({
    team,
    members,
    invitations,
}: {
    team: Team;
    members: Member[];
    invitations: Invitation[];
}) {
    const isOwner = team.role === 'owner';
    const current = usePage<SharedProps>().props.current_team?.id === team.id;
    // (ai) From an inbox note ("… added you to …") straight to the team's agreements.
    const open = () => router.put(`/teams/${team.id}/current`, {}, { onSuccess: () => router.visit('/agreements') });

    return (
        <Page eyebrow="Team" title={team.name} aside={!current && <Button onClick={open}>Open its agreements</Button>}>
            <div className="grid gap-6 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
                <div className="space-y-6">
                    <Table head={['Name', 'Email', 'Role', '']}>
                        {members.map((member) => (
                            <tr key={member.user_id}>
                                <td className="px-3 py-2">{member.name}</td>
                                <td className="px-3 py-2">{member.email}</td>
                                <td className="px-3 py-2">
                                    <Badge tone={member.role === 'owner' ? 'info' : 'neutral'}>{member.role}</Badge>
                                </td>
                                <td className="px-3 py-2 text-right">
                                    {isOwner && member.role !== 'owner' && (
                                        <Link
                                            href={`/teams/${team.id}/members/${member.user_id}`}
                                            method="delete"
                                            as="button"
                                            className="text-red-700 underline"
                                        >
                                            Remove
                                        </Link>
                                    )}
                                </td>
                            </tr>
                        ))}
                    </Table>

                    {invitations.length > 0 && (
                        <Table head={['Waiting to sign up', 'Role', '']}>
                            {invitations.map((invitation) => (
                                <tr key={invitation.id}>
                                    <td className="px-3 py-2">{invitation.email}</td>
                                    <td className="px-3 py-2">{invitation.role}</td>
                                    <td className="px-3 py-2 text-right">
                                        {isOwner && (
                                            <Link
                                                href={`/teams/${team.id}/invitations/${invitation.id}`}
                                                method="delete"
                                                as="button"
                                                className="underline"
                                            >
                                                Cancel
                                            </Link>
                                        )}
                                    </td>
                                </tr>
                            ))}
                        </Table>
                    )}
                </div>

                {isOwner && (
                    <Card title="Invite someone">
                        <Form action={`/teams/${team.id}/members`} method="post" resetOnSuccess className="space-y-4">
                            {({ errors, processing }) => (
                                <>
                                    <TextField label="Email" name="email" type="email" required error={errors.email} />
                                    <label className="block text-sm">
                                        <span className="font-medium text-stone-700">Role</span>
                                        <select
                                            name="role"
                                            defaultValue="member"
                                            className="mt-1 block w-full rounded-md border border-stone-300 px-2 py-2"
                                        >
                                            <option value="member">Member</option>
                                            <option value="owner">Owner</option>
                                        </select>
                                    </label>
                                    <Button type="submit" disabled={processing}>
                                        Invite
                                    </Button>
                                    <p className="text-xs text-stone-500">
                                        People with an account join right away; anyone else joins when they sign up with
                                        this email.
                                    </p>
                                </>
                            )}
                        </Form>
                    </Card>
                )}
            </div>
        </Page>
    );
}
