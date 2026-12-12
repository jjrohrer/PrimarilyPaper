import { router, usePage } from '@inertiajs/react';

import { Badge, Button, Page, Table } from '../../../ui';
import type { SharedProps } from '../../../ui';

interface Account {
    id: number;
    name: string;
    email: string;
    is_admin: boolean;
    disabled: boolean;
    created_at: string;
}

export default function AdminIndex({ accounts }: { accounts: Account[] }) {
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
                                </div>
                            )}
                        </td>
                    </tr>
                ))}
            </Table>
        </Page>
    );
}
