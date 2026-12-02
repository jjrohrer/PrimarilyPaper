import { Form, Link } from '@inertiajs/react';

import { AuthCard, Button, TextField } from '../../../ui';

export default function ForgotPassword() {
    return (
        <AuthCard
            title="Reset your password"
            footer={
                <Link href="/login" className="underline">
                    Back to sign in
                </Link>
            }
        >
            <Form action="/forgot-password" method="post" className="space-y-4">
                {({ errors, processing }) => (
                    <>
                        <TextField
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            autoFocus
                            error={errors.email}
                        />
                        <Button type="submit" disabled={processing} className="w-full">
                            Email me a reset link
                        </Button>
                    </>
                )}
            </Form>
        </AuthCard>
    );
}
