import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { AuthCard, Button } from '../../../ui';
import type { SharedProps, Team } from '../../../ui';

interface Request {
    client_id: string;
    redirect_uri: string;
    code_challenge: string;
    state: string;
}

interface Props {
    problem?: string;
    client?: string;
    returns_to?: string;
    teams?: Team[];
    current_team?: string | null;
    request?: Request;
}

/**
 * (ai) MCP browser sign-in: an AI tool (Claude Code, Codex…) asks to connect, and the person picks the team it may
 * work in. What it can do is said plainly: read, review and suggest; never publish or accept.
 */
export default function Authorize({ problem, client, returns_to, teams = [], current_team, request }: Props) {
    const viewer = usePage<SharedProps>().props.viewer;
    const [team, setTeam] = useState(current_team ?? teams[0]?.id ?? '');
    const [sending, setSending] = useState<'approve' | 'deny' | null>(null);

    if (problem || !request || !client) {
        return (
            <AuthCard
                title="Can't connect"
                footer={
                    <Link href="/agreements" className="underline">
                        Go to your agreements
                    </Link>
                }
            >
                <p className="text-sm text-stone-700">{problem}</p>
            </AuthCard>
        );
    }

    const decide = (approve: boolean) => {
        setSending(approve ? 'approve' : 'deny');
        router.post('/oauth/authorize', { ...request, team_id: team, approve }, { onFinish: () => setSending(null) });
    };

    return (
        <AuthCard
            title={`Connect ${client}`}
            footer={
                <span>
                    Signed in as {viewer?.name}. Not you?{' '}
                    <Link href="/logout" method="post" as="button" className="underline">
                        Sign out
                    </Link>
                </span>
            }
        >
            <div className="space-y-4 text-sm text-stone-700">
                <p>
                    <span className="font-medium text-stone-900">{client}</span> wants to work with your agreements. It
                    will be able to:
                </p>
                <ul className="list-disc space-y-1 pl-5">
                    <li>read the team&apos;s agreements and their versions</li>
                    <li>post reviews and suggest changes, for a person to accept or reject</li>
                </ul>
                <p className="text-stone-500">It can&apos;t publish, accept its own suggestions, or see other teams.</p>

                <fieldset>
                    <legend className="mb-1 font-medium text-stone-900">Team</legend>
                    <div className="space-y-1">
                        {teams.map((each) => (
                            <label key={each.id} className="flex items-center gap-2">
                                <input
                                    type="radio"
                                    name="team_id"
                                    value={each.id}
                                    checked={team === each.id}
                                    onChange={() => setTeam(each.id)}
                                />
                                {each.name}
                            </label>
                        ))}
                    </div>
                </fieldset>

                <div className="flex gap-2 pt-1">
                    <Button className="flex-1" disabled={sending !== null || !team} onClick={() => decide(true)}>
                        {sending === 'approve' ? 'Connecting…' : 'Approve'}
                    </Button>
                    <Button
                        variant="secondary"
                        className="flex-1"
                        disabled={sending !== null}
                        onClick={() => decide(false)}
                    >
                        Deny
                    </Button>
                </div>
                <p className="text-xs text-stone-500">
                    Then you&apos;ll go back to {returns_to}. You can disconnect it any time on your profile.
                </p>
            </div>
        </AuthCard>
    );
}
