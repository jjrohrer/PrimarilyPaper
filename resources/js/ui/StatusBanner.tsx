const tones = {
    success: 'bg-success-soft text-success-ink ring-success-line',
    warning: 'bg-warning-soft text-warning-ink ring-warning-line',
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
