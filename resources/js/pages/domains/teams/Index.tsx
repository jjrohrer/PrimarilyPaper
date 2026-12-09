import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import { Badge, Button, Card, Modal, ModalButtons, Page, TextField } from '../../../ui';
import type { Team } from '../../../ui';

export default function TeamsIndex({ teams }: { teams: Team[] }) {
    const [creating, setCreating] = useState(false);

    return (
        <Page title="Teams" aside={<Button onClick={() => setCreating(true)}>New team</Button>}>
            <div className="max-w-2xl">
                <div className="space-y-3">
                    {teams.map((team) => (
                        <Card key={team.id}>
                            <div className="flex items-center justify-between gap-3">
                                <Link href={`/teams/${team.id}`} className="font-medium underline">
                                    {team.name}
                                </Link>
                                <span className="flex gap-1">
                                    {team.personal && <Badge>Personal</Badge>}{' '}
                                    <Badge tone={team.role === 'owner' ? 'info' : 'neutral'}>
                                        {team.role === 'owner' ? 'Owner' : 'Member'}
                                    </Badge>
                                </span>
                            </div>
                        </Card>
                    ))}
                </div>
            </div>
            <Modal open={creating} onClose={() => setCreating(false)} title="New team">
                <Form
                    action="/teams"
                    method="post"
                    resetOnSuccess
                    onSuccess={() => setCreating(false)}
                    className="space-y-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <TextField label="Team name" name="name" required autoFocus error={errors.name} />
                            <p className="text-xs text-stone-500">You will own it and switch to it.</p>
                            <ModalButtons
                                processing={processing}
                                onCancel={() => setCreating(false)}
                                label="Create team"
                            />
                        </>
                    )}
                </Form>
            </Modal>
        </Page>
    );
}
