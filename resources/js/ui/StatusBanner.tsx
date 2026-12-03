const tones = {
    success: 'bg-emerald-50 text-emerald-900 ring-emerald-200',
    warning: 'bg-amber-50 text-amber-900 ring-amber-300',
};

/**
 * (ai) A one-line note after an action: a confirmation ("Profile saved.") or, in amber, something that didn't
 * happen and why ("Too many attempts. Please wait 18 seconds and try again.").
 */
export function StatusBanner({
    message,
    tone = 'success',
}: {
    message: string | null | undefined;
    tone?: keyof typeof tones;
}) {
    if (!message) {
        return null;
    }

    return (
        <p
            role={tone === 'warning' ? 'alert' : 'status'}
            className={`mb-6 rounded-md px-3 py-2 text-sm ring-1 ${tones[tone]}`}
        >
            {message}
        </p>
    );
}
