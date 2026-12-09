import { router, usePage } from '@inertiajs/react';

import { Badge, Button, Card, Page } from '../../../ui';
import type { SharedProps } from '../../../ui';

/**
 * (ai) Pick the team to work in. Everything you see (agreements, tokens, invitations) belongs to the current team;
 * switching takes you to its agreements.
 */
export default function Switch() {
    const { teams, current_team } = usePage<SharedProps>().props;
    const choose = (id: string) =>
        router.put(`/teams/${id}/current`, {}, { onSuccess: () => router.visit('/agreements') });

    return (
        <Page title="Switch team">
            <p className="mb-6 max-w-2xl text-sm text-stone-600">
                Agreements, AI tokens and invitations belong to a team. Pick the one to work in; you can switch back at
                any time.
            </p>
            <div className="grid gap-3 sm:grid-cols-2">
                {teams.map((team) => {
                    const current = team.id === current_team?.id;
                    return (
                        <Card key={team.id}>
                            <div className="flex items-center gap-3">
                                <div className="min-w-0 flex-1">
                                    <p className="font-semibold">{team.name}</p>
                                    <p className="mt-1 flex gap-2 text-xs text-stone-500">
                                        <Badge tone={team.role === 'owner' ? 'info' : 'neutral'}>
                                            {team.role === 'owner' ? 'Owner' : 'Member'}
                                        </Badge>{' '}
                                        {team.personal && <Badge>Personal</Badge>}
                                    </p>
                                </div>
                                {current ? (
                                    <span className="text-sm font-medium text-indigo-700">Current</span>
                                ) : (
                                    <Button variant="secondary" onClick={() => choose(team.id)}>
                                        Switch
                                    </Button>
                                )}
                            </div>
                        </Card>
                    );
                })}
            </div>
        </Page>
    );
}
