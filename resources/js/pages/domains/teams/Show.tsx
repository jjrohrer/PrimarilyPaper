import { Form, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { Badge, Button, Modal, ModalButtons, Page, Table, TextField } from '../../../ui';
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
    const [inviting, setInviting] = useState(false);
    const [removing, setRemoving] = useState<Member | null>(null);
    const current = usePage<SharedProps>().props.current_team?.id === team.id;
    // (ai) From an inbox note ("… added you to …") straight to the team's agreements.
    const open = () => router.put(`/teams/${team.id}/current`, {}, { onSuccess: () => router.visit('/agreements') });

    return (
        <Page
            eyebrow="Team"
            title={team.name}
            aside={
                <div className="flex gap-2">
                    {isOwner && (
                        <Button variant={current ? 'primary' : 'secondary'} onClick={() => setInviting(true)}>
                            Invite member
                        </Button>
                    )}
                    {!current && <Button onClick={open}>Open its agreements</Button>}
                </div>
            }
        >
            <div className="grid gap-6 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
                <div className="space-y-6">
                    <Table head={['Name', 'Email', 'Role', '']}>
                        {members.map((member) => (
                            <tr key={member.user_id}>
                                <td className="px-3 py-2">{member.name}</td>
                                <td className="px-3 py-2">{member.email}</td>
                                <td className="px-3 py-2">
                                    <Badge tone={member.role === 'owner' ? 'info' : 'neutral'}>
                                        {member.role === 'owner' ? 'Owner' : 'Member'}
                                    </Badge>
                                </td>
                                <td className="px-3 py-2 text-right">
                                    {isOwner && member.role !== 'owner' && (
                                        <button
                                            type="button"
                                            onClick={() => setRemoving(member)}
                                            className="cursor-pointer text-red-700 underline"
                                        >
                                            Remove
                                        </button>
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
                                    <td className="px-3 py-2">{invitation.role === 'owner' ? 'Owner' : 'Member'}</td>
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
            </div>
            <Modal open={removing !== null} onClose={() => setRemoving(null)} title="Remove from the team?">
                {removing && (
                    <div className="space-y-4 text-sm text-stone-700">
                        <p>
                            <span className="font-medium text-stone-900">{removing.name}</span> ({removing.email}) will
                            lose access to {team.name}&apos;s agreements. Requests they were sent to sign or review as a
                            person stay theirs; signing requests they sent stay open until you withdraw them.
                        </p>
                        <div className="flex justify-end gap-2">
                            <Button variant="secondary" onClick={() => setRemoving(null)}>
                                Cancel
                            </Button>
                            <Button
                                onClick={() =>
                                    router.delete(`/teams/${team.id}/members/${removing.user_id}`, {
                                        onSuccess: () => setRemoving(null),
                                    })
                                }
                            >
                                Remove
                            </Button>
                        </div>
                    </div>
                )}
            </Modal>
            <Modal open={inviting} onClose={() => setInviting(false)} title={`Invite member to ${team.name}`}>
                <Form
                    action={`/teams/${team.id}/members`}
                    method="post"
                    resetOnSuccess
                    onSuccess={() => setInviting(false)}
                    className="space-y-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <TextField
                                label="Email"
                                name="email"
                                type="email"
                                required
                                autoFocus
                                error={errors.email}
                            />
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
                            <p className="text-xs text-stone-500">
                                A member can read, edit, publish and send the team&apos;s agreements. An owner can also
                                invite and remove people. People with an account join right away and get an email and an
                                inbox note; anyone else gets an email and joins when they sign up with it.
                            </p>
                            <ModalButtons processing={processing} onCancel={() => setInviting(false)} label="Invite" />
                        </>
                    )}
                </Form>
            </Modal>
        </Page>
    );
}
