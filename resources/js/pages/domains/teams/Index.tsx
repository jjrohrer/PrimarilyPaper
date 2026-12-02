import { Form, Link } from '@inertiajs/react';

import { Badge, Button, Card, Page, TextField } from '../../../ui';
import type { Team } from '../../../ui';

export default function TeamsIndex({ teams }: { teams: Team[] }) {
    return (
        <Page title="Teams">
            <div className="grid gap-6 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
                <div className="space-y-3">
                    {teams.map((team) => (
                        <Card key={team.id}>
                            <div className="flex items-center justify-between gap-3">
                                <Link href={`/teams/${team.id}`} className="font-medium underline">
                                    {team.name}
                                </Link>
                                <span className="space-x-1">
                                    {team.personal && <Badge>personal</Badge>}
                                    <Badge tone={team.role === 'owner' ? 'info' : 'neutral'}>{team.role}</Badge>
                                </span>
                            </div>
                        </Card>
                    ))}
                </div>
                <Card title="New team">
                    <Form action="/teams" method="post" resetOnSuccess className="space-y-4">
                        {({ errors, processing }) => (
                            <>
                                <TextField label="Team name" name="name" required error={errors.name} />
                                <Button type="submit" disabled={processing}>
                                    Create team
                                </Button>
                            </>
                        )}
                    </Form>
                </Card>
            </div>
        </Page>
    );
}
