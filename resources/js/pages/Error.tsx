import { Head } from '@inertiajs/react';
interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <>
            <div className="flex min-h-screen items-center justify-center bg-paper px-6 text-ink">
                <Head title={`${error.status} ${error.message}`} />
                <main className="flex items-center gap-4 text-ink-3">
                    <span className="border-r border-line pr-4 text-lg font-medium text-ink">{error.status}</span>
                    <p className="text-sm">{error.message}</p>
                </main>
            </div>
        </>
    );
}
