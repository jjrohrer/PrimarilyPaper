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
            <Table head={['Name', 'Email', 'Access', '']}>
                {accounts.map((account) => (
                    <tr key={account.id} className={account.disabled ? 'text-ink-faint' : ''}>
                        <td className="px-3 py-2">{account.name}</td>
                        <td className="px-3 py-2">{account.email}</td>
                        <td className="space-x-1 px-3 py-2">
                            {account.is_admin && <Badge tone="info">admin</Badge>}
                            {account.disabled && <Badge tone="blocker">disabled</Badge>}
                        </td>
                        <td className="space-x-2 px-3 py-2 text-right whitespace-nowrap">
                            {account.id !== viewer?.id && (
                                <>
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
                                </>
                            )}
                        </td>
                    </tr>
                ))}
            </Table>
        </Page>
    );
}
