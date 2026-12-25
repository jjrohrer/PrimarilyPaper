import { router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import { Badge, Button, ConfirmModal, MenuItem, MoreMenu, Page, Table } from '../../../ui';
import type { SharedProps } from '../../../ui';

interface Account {
    id: number;
    name: string;
    email: string;
    is_admin: boolean;
    disabled: boolean;
    created_at: string;
}

export default function AdminIndex({
    accounts,
    can_impersonate,
}: {
    accounts: Account[];
    /** (ai) Outside production, and not already impersonating someone. */
    can_impersonate: boolean;
}) {
    const [impersonating, setImpersonating] = useState<Account | null>(null);
    const { viewer } = usePage<SharedProps>().props;
    const change = (account: Account, data: { disabled?: boolean; is_admin?: boolean }) =>
        router.put(`/admin/users/${account.id}`, data, { preserveScroll: true });

    return (
        <Page eyebrow="Admin" title="Users">
            {/* (ai) On a phone the email and access badges sit under the name, so the buttons stay on screen (A11Y-54). */}
            <Table head={['Name', 'Email', 'Access', '']} wide={[1, 2]}>
                {accounts.map((account) => (
                    <tr key={account.id} className={account.disabled ? 'text-ink-3' : ''}>
                        <td className="px-3 py-2">
                            {account.name}
                            <span className="block break-all text-ink-3 sm:hidden">{account.email}</span>
                            <span className="mt-1 flex gap-1 sm:hidden">
                                {account.is_admin && <Badge tone="info">admin</Badge>}
                                {account.disabled && <Badge tone="blocker">disabled</Badge>}
                            </span>
                        </td>
                        <td className="hidden px-3 py-2 break-all sm:table-cell">{account.email}</td>
                        <td className="hidden space-x-1 px-3 py-2 sm:table-cell">
                            {account.is_admin && <Badge tone="info">admin</Badge>}
                            {account.disabled && <Badge tone="blocker">disabled</Badge>}
                        </td>
                        <td className="px-3 py-2 text-right">
                            {account.id !== viewer?.id && (
                                <div className="flex flex-wrap justify-end gap-2">
                                    <Button
                                        variant="secondary"
                                        onClick={() => change(account, { is_admin: !account.is_admin })}
                                    >
                                        {account.is_admin ? 'Remove admin' : 'Make admin'}
                                    </Button>
                                    <Button
                                        variant={account.disabled ? 'secondary' : 'danger'}
                                        onClick={() => change(account, { disabled: !account.disabled })}
                                    >
                                        {account.disabled ? 'Enable' : 'Disable'}
                                    </Button>
                                    {can_impersonate && !account.disabled && (
                                        <MoreMenu kebab label={`More actions for ${account.name}`}>
                                            <MenuItem onClick={() => setImpersonating(account)}>Impersonate…</MenuItem>
                                        </MoreMenu>
                                    )}
                                </div>
                            )}
                        </td>
                    </tr>
                ))}
            </Table>
            <ConfirmModal
                open={impersonating !== null}
                title={`Impersonate ${impersonating?.name ?? ''}?`}
                confirm="Impersonate"
                onCancel={() => setImpersonating(null)}
                onConfirm={() => impersonating && router.post(`/admin/users/${impersonating.id}/impersonation`)}
            >
                You will be signed in as {impersonating?.email}. Anything you do is recorded as theirs. Sign out to
                return to your own account.
            </ConfirmModal>
        </Page>
    );
}
