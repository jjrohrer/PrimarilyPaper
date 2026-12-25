import { Form, Link, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { Badge, Button, Card, CopyBox, DetailList, Modal, ModalButtons, Page, Table, TextField } from '../../../ui';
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
    const [editing, setEditing] = useState<'details' | 'password' | 'token' | null>(null);
    const teamName = (id: string) => teams.find((team) => team.id === id)?.name ?? 'a team you left';

    return (
        <Page title="Profile" eyebrow={profile.email}>
            <div className="grid gap-6 lg:grid-cols-2">
                <Card
                    title="Your details"
                    action={
                        <Button variant="secondary" onClick={() => setEditing('details')}>
                            Edit…
                        </Button>
                    }
                >
                    <DetailList
                        items={[
                            { label: 'Name', value: profile.name },
                            {
                                label: 'Email',
                                value: (
                                    <span className="flex flex-wrap items-center gap-2">
                                        <span className="min-w-0 break-all">{profile.email}</span>
                                        <Badge tone={profile.email_verified ? 'info' : 'neutral'}>
                                            {profile.email_verified ? 'confirmed' : 'not confirmed'}
                                        </Badge>
                                    </span>
                                ),
                            },
                        ]}
                    />
                </Card>

                <Card
                    title="Password"
                    action={
                        <Button variant="secondary" onClick={() => setEditing('password')}>
                            Change…
                        </Button>
                    }
                >
                    <DetailList items={[{ label: 'Password', value: '••••••••' }]} />
                </Card>
            </div>

            <Modal open={editing === 'details'} onClose={() => setEditing(null)} title="Edit your details">
                <Form action="/profile" method="put" onSuccess={() => setEditing(null)} className="space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <TextField
                                label="Name"
                                name="name"
                                autoComplete="name"
                                defaultValue={profile.name}
                                required
                                autoFocus
                                error={errors.name}
                            />
                            <TextField
                                label="Email"
                                name="email"
                                type="email"
                                autoComplete="email"
                                defaultValue={profile.email}
                                required
                                error={errors.email}
                            />
                            <p className="text-xs text-ink-3">
                                Changing your email sends a link to confirm the new one.
                            </p>
                            <ModalButtons processing={processing} onCancel={() => setEditing(null)} label="Save" />
                        </>
                    )}
                </Form>
            </Modal>

            <Modal open={editing === 'password'} onClose={() => setEditing(null)} title="Change your password">
                <Form
                    action="/profile/password"
                    method="put"
                    resetOnSuccess
                    onSuccess={() => setEditing(null)}
                    className="space-y-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <TextField
                                label="Current password"
                                name="current_password"
                                type="password"
                                autoComplete="current-password"
                                autoFocus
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
                            <ModalButtons
                                processing={processing}
                                onCancel={() => setEditing(null)}
                                label="Change password"
                            />
                        </>
                    )}
                </Form>
            </Modal>

            <section className="mt-8">
                <h2 className="mb-1 text-lg font-semibold">AI access (MCP)</h2>
                <p className="mb-2 max-w-2xl text-sm text-ink-2">
                    Connect Claude Code, Codex or another MCP client so it can read, review and suggest changes to your
                    team&apos;s agreements. In a terminal, run:
                </p>
                <div className="mb-2 max-w-2xl">
                    <CopyBox
                        text={`claude mcp add --transport http principallypaper ${mcp_url}`}
                        name="Claude Code command"
                    />
                </div>
                <p className="mb-6 max-w-2xl text-sm text-ink-2">
                    The first time it&apos;s used, your browser opens here to approve it and pick a team. The connection
                    renews itself; disconnect it below at any time.
                </p>

                <h3 className="mb-1 text-sm font-semibold">Personal access tokens</h3>
                <p className="mb-3 max-w-2xl text-sm text-ink-2">
                    For tools that can&apos;t open a browser. A token acts for your current team and is shown once.
                </p>

                {issued && (
                    <div className="mb-4 rounded-lg border border-warning-line bg-warning-soft p-4 text-sm">
                        <p className="font-medium">Copy this now. It won&apos;t be shown again.</p>
                        <div className="mt-2">
                            <CopyBox text={issued.connect_command} name="Command for the new token" />
                        </div>
                    </div>
                )}

                <Button variant="secondary" onClick={() => setEditing('token')} className="mb-4">
                    Create a token…
                </Button>
                <Modal open={editing === 'token'} onClose={() => setEditing(null)} title="Create a token">
                    <Form
                        action="/profile/tokens"
                        method="post"
                        resetOnSuccess
                        onSuccess={() => setEditing(null)}
                        className="space-y-4"
                    >
                        {({ errors, processing }) => (
                            <>
                                <TextField
                                    label="Token name"
                                    name="name"
                                    placeholder="Claude Code on my laptop"
                                    required
                                    autoFocus
                                    error={errors.name}
                                />
                                <p className="text-xs text-ink-3">
                                    It acts for your current team. You&apos;ll see it once, right after creating it.
                                </p>
                                <ModalButtons
                                    processing={processing}
                                    onCancel={() => setEditing(null)}
                                    label="Create token"
                                />
                            </>
                        )}
                    </Form>
                </Modal>

                <Table head={['Name', 'Team', 'How', 'Last used', '']}>
                    {tokens.map((token) => (
                        <tr key={token.id}>
                            <td className="px-3 py-2">{token.name}</td>
                            <td className="px-3 py-2">{teamName(token.team_id)}</td>
                            <td className="px-3 py-2 text-ink-2">{token.browser ? 'Browser sign-in' : 'Token'}</td>
                            <td className="px-3 py-2 text-ink-2">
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
                                    className="text-danger-ink underline"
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
