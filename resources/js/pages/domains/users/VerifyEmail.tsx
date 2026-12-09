import { Form, Link } from '@inertiajs/react';

import { AuthCard, Button, TextButton } from '../../../ui';

/** (ai) Shown after sign-up, after changing your email, and whenever an unconfirmed account opens the app. */
export default function VerifyEmail({ email, bypass }: { email: string; bypass: string | null }) {
    return (
        <AuthCard
            title="Check your inbox"
            footer={
                <span className="flex justify-center gap-4">
                    <Link href="/profile" className="underline">
                        Wrong address? Change it
                    </Link>
                    <Link href="/logout" method="post" as="button" className="underline">
                        Sign out
                    </Link>
                </span>
            }
        >
            <div className="space-y-4 text-sm text-ink-2">
                <p>
                    We've sent a link to <span className="font-medium text-ink">{email}</span>. Open it to confirm your
                    email, and you'll go straight to your agreements.
                </p>
                <p className="text-ink-3">Nothing there? Check your spam folder, or send a new link.</p>
                <Form action="/verify-email" method="post">
                    {({ processing }) => (
                        <Button type="submit" variant="secondary" disabled={processing} className="w-full">
                            Send a new link
                        </Button>
                    )}
                </Form>
                {bypass && (
                    <Form
                        action="/verify-email/bypass"
                        method="post"
                        className="border-t border-dashed border-line pt-3 text-center text-xs text-ink-3"
                    >
                        {({ processing }) => (
                            <>
                                Testing on {bypass}?{' '}
                                <TextButton type="submit" disabled={processing}>
                                    Confirm without the email
                                </TextButton>{' '}
                                (not available in production)
                            </>
                        )}
                    </Form>
                )}
            </div>
        </AuthCard>
    );
}
