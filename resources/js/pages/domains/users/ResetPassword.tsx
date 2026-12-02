import { Form } from '@inertiajs/react';

import { AuthCard, Button, TextField } from '../../../ui';

export default function ResetPassword({ token, email }: { token: string; email: string }) {
    return (
        <AuthCard title="Choose a new password">
            <Form
                action="/reset-password"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="space-y-4"
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="token" value={token} />
                        <TextField
                            label="Email"
                            name="email"
                            type="email"
                            defaultValue={email}
                            readOnly
                            autoComplete="username"
                            error={errors.email}
                        />
                        <TextField
                            label="New password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            autoFocus
                            error={errors.password}
                        />
                        <TextField
                            label="Confirm new password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                        />
                        <Button type="submit" disabled={processing} className="w-full">
                            Save password
                        </Button>
                    </>
                )}
            </Form>
        </AuthCard>
    );
}
