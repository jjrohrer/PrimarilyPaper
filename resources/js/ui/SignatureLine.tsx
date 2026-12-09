/**
 * (ai) A typed signature in the serif italic on a rule, as on paper. It uses `signature-ink`, never the link accent,
 * so it reads as a pen mark. Unsigned lines stay blank; a declined one says so in the faint ink.
 */
export function SignatureLine({
    state,
    name,
    label = 'Signature',
}: {
    state: 'signed' | 'pending' | 'declined';
    name?: string | null;
    label?: string;
}) {
    return (
        <div>
            <p
                className={`min-h-10 border-b border-ink-faint pb-1 font-serif text-3xl italic ${state === 'signed' ? 'text-signature-ink' : 'text-ink-faint'}`}
            >
                {state === 'signed' ? name : state === 'declined' ? 'Declined' : ''}
            </p>
            <p className="mt-0.5 text-xs tracking-wide text-ink-faint uppercase">{label}</p>
        </div>
    );
}
