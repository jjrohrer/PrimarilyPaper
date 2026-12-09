/**
 * (ai) Cover Page fields left blank, before publishing or sending for signature: a blank field is printed and signed
 * as "not filled in" (a tester signed two), so the person confirms it is intended before the button works.
 */
export function BlankFields({
    fields,
    confirmed,
    onConfirm,
    action = 'publish',
}: {
    fields: string[];
    confirmed: boolean;
    onConfirm: (confirmed: boolean) => void;
    action?: 'publish' | 'send';
}) {
    return (
        <div className="w-full rounded-md bg-warning-soft px-3 py-2 text-sm text-warning-ink ring-1 ring-warning-line">
            <p>
                {fields.length === 1 ? 'This Cover Page field is blank' : 'These Cover Page fields are blank'}:{' '}
                <span className="font-medium">{fields.join(', ')}</span>. Blank fields appear as “not filled in” in the{' '}
                {action === 'publish' ? 'published' : 'signed'} text.
            </p>
            <label className="mt-2 flex items-center gap-2">
                <input type="checkbox" checked={confirmed} onChange={(event) => onConfirm(event.target.checked)} />
                {action === 'publish' ? 'Publish with blank fields' : 'Send with blank fields'}
            </label>
        </div>
    );
}
