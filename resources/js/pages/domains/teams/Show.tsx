import { Form, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { Badge, Button, Modal, ModalButtons, Page, Select, Table, TextButton, TextField } from '../../../ui';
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
                <div className="flex flex-wrap gap-2">
                    {isOwner && (
                        <Button variant={current ? 'primary' : 'secondary'} onClick={() => setInviting(true)}>
                            Invite member…
                        </Button>
                    )}
                    {!current && <Button onClick={open}>Open its agreements</Button>}
                </div>
            }
        >
            <div className="grid grid-cols-1 gap-6 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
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
                                        <TextButton tone="danger" onClick={() => setRemoving(member)}>
                                            Remove<span className="sr-only"> {member.name}</span>…
                                        </TextButton>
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
                    <div className="space-y-4 text-sm text-ink-2">
                        <p>
                            <span className="font-medium text-ink">{removing.name}</span> ({removing.email}) will lose
                            access to {team.name}&apos;s agreements. Requests they were sent to sign or review as a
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
                            <Select label="Role" name="role" defaultValue="member">
                                <option value="member">Member</option>
                                <option value="owner">Owner</option>
                            </Select>
                            <p className="text-xs text-ink-3">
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
