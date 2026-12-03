import { Form, Link, usePage } from '@inertiajs/react';

import { Button, Card, Page, Table, TextField } from '../../../ui';
import type { SharedProps, Team, Viewer } from '../../../ui';

interface Token {
    id: string;
    name: string;
    team_id: string;
    last_used_at: string | null;
    browser: boolean;
    created_at: string;
}

interface IssuedToken {
    plain_token: string;
    connect_command: string;
}

interface Props {
    profile: Viewer;
    tokens: Token[];
    teams: Team[];
    mcp_url: string;
}

export default function Profile({ profile, tokens, teams, mcp_url }: Props) {
    const page = usePage<SharedProps>();
    const issued = page.flash?.issued_token as IssuedToken | undefined;
    const teamName = (id: string) => teams.find((team) => team.id === id)?.name ?? 'a team you left';

    return (
        <Page title="Profile" eyebrow={profile.email}>
            <div className="grid gap-6 lg:grid-cols-2">
                <Card title="Your details">
                    <Form action="/profile" method="put" className="space-y-4">
                        {({ errors, processing }) => (
                            <>
                                <TextField
                                    label="Name"
                                    name="name"
                                    defaultValue={profile.name}
                                    required
                                    error={errors.name}
                                />
                                <TextField
                                    label="Email"
                                    name="email"
                                    type="email"
                                    defaultValue={profile.email}
                                    required
                                    error={errors.email}
                                />
                                <Button type="submit" disabled={processing}>
                                    Save
                                </Button>
                            </>
                        )}
                    </Form>
                </Card>

                <Card title="Password">
                    <Form action="/profile/password" method="put" resetOnSuccess className="space-y-4">
                        {({ errors, processing }) => (
                            <>
                                <TextField
                                    label="Current password"
                                    name="current_password"
                                    type="password"
                                    autoComplete="current-password"
                                    error={errors.current_password}
                                />
                                <TextField
                                    label="New password"
                                    name="password"
                                    type="password"
                                    autoComplete="new-password"
                                    error={errors.password}
                                />
                                <TextField
                                    label="Confirm new password"
                                    name="password_confirmation"
                                    type="password"
                                    autoComplete="new-password"
                                />
                                <Button type="submit" disabled={processing}>
                                    Change password
                                </Button>
                            </>
                        )}
                    </Form>
                </Card>
            </div>

            <section className="mt-8">
                <h2 className="mb-1 text-lg font-semibold">AI access (MCP)</h2>
                <p className="mb-2 max-w-2xl text-sm text-stone-600">
                    Connect Claude Code, Codex or another MCP client so it can read, review and suggest changes to your
                    team&apos;s agreements. In a terminal, run:
                </p>
                <pre className="mb-2 max-w-2xl overflow-x-auto rounded bg-stone-100 p-2 font-mono text-xs ring-1 ring-stone-200">
                    claude mcp add --transport http primarilypaper {mcp_url}
                </pre>
                <p className="mb-6 max-w-2xl text-sm text-stone-600">
                    The first time it&apos;s used, your browser opens here to approve it and pick a team. The connection
                    renews itself; disconnect it below at any time.
                </p>

                <h3 className="mb-1 text-sm font-semibold">Or create a token by hand</h3>
                <p className="mb-3 max-w-2xl text-sm text-stone-600">
                    For tools that can&apos;t open a browser. A token acts for your current team and is shown once.
                </p>

                {issued && (
                    <div className="mb-4 rounded-lg border border-amber-300 bg-amber-50 p-4 text-sm">
                        <p className="font-medium">Copy this now. It won&apos;t be shown again.</p>
                        <pre className="mt-2 overflow-x-auto rounded bg-white p-2 font-mono text-xs ring-1 ring-amber-200">
                            {issued.connect_command}
                        </pre>
                    </div>
                )}

                <Form
                    action="/profile/tokens"
                    method="post"
                    resetOnSuccess
                    className="mb-4 flex flex-wrap items-end gap-3"
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="w-64">
                                <TextField
                                    label="Token name"
                                    name="name"
                                    placeholder="Claude Code on my laptop"
                                    required
                                    error={errors.name}
                                />
                            </div>
                            <Button type="submit" disabled={processing}>
                                Create token
                            </Button>
                        </>
                    )}
                </Form>

                <Table head={['Name', 'Team', 'How', 'Last used', '']}>
                    {tokens.map((token) => (
                        <tr key={token.id}>
                            <td className="px-3 py-2">{token.name}</td>
                            <td className="px-3 py-2">{teamName(token.team_id)}</td>
                            <td className="px-3 py-2 text-stone-600">{token.browser ? 'Browser sign-in' : 'Token'}</td>
                            <td className="px-3 py-2 text-stone-600">
                                {token.last_used_at
                                    ? new Date(token.last_used_at).toLocaleString([], {
                                          dateStyle: 'medium',
                                          timeStyle: 'short',
                                      })
                                    : 'Never'}
                            </td>
                            <td className="px-3 py-2 text-right">
                                <Link
                                    href={`/profile/tokens/${token.id}`}
                                    method="delete"
                                    as="button"
                                    className="text-red-700 underline"
                                >
                                    {token.browser ? 'Disconnect' : 'Revoke'}
                                </Link>
                            </td>
                        </tr>
                    ))}
                </Table>
            </section>
        </Page>
    );
}
