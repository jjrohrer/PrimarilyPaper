/** (ai) A one-line confirmation after an action ("Profile saved."). */
export function StatusBanner({ message }: { message: string | null | undefined }) {
    if (!message) {
        return null;
    }

    return (
        <p className="mb-6 rounded-md bg-emerald-50 px-3 py-2 text-sm text-emerald-900 ring-1 ring-emerald-200">
            {message}
        </p>
    );
}
