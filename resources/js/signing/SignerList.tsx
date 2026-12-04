/** (ai) Who signs an agreement and where each of them is: waiting, opened, signed (with the typed name), declined. */

export type SignerState = 'waiting' | 'viewed' | 'signed' | 'declined';

export interface Signer {
    id: string;
    party: string;
    organization: string | null;
    name: string;
    email: string | null;
    state: SignerState;
    signed_at: string | null;
    signed_name: string | null;
    decline_reason: string | null;
}

export const when = (at: string) => new Date(at).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' });

export function SignerList({ signers }: { signers: Signer[] }) {
    return (
        <ul className="divide-y divide-stone-200">
            {signers.map((signer) => (
                <li
                    key={signer.id}
                    className="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 py-2 text-sm"
                >
                    <span>
                        <span className="font-medium">{signer.name}</span>
                        {signer.email && <span className="text-stone-500"> · {signer.email}</span>}
                        <span className="block text-stone-600">
                            for {signer.party}
                            {signer.organization ? ` (${signer.organization})` : ''}
                        </span>
                    </span>
                    <span className="text-right">
                        <SignerStatus signer={signer} />
                    </span>
                </li>
            ))}
        </ul>
    );
}

function SignerStatus({ signer }: { signer: Signer }) {
    if (signer.state === 'signed' && signer.signed_at)
        return (
            <span className="text-emerald-700">
                ✓ Signed “{signer.signed_name}”, {when(signer.signed_at)}
            </span>
        );
    if (signer.state === 'declined')
        return (
            <span className="text-red-700">Declined{signer.decline_reason ? `: “${signer.decline_reason}”` : ''}</span>
        );
    if (signer.state === 'viewed') return <span className="text-stone-600">Opened, not signed yet</span>;
    return <span className="text-stone-500">Waiting</span>;
}
