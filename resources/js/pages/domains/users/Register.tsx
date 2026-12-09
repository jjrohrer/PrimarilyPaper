import { Form, Link } from '@inertiajs/react';

import { AuthCard, Button, TextField } from '../../../ui';

export default function Register() {
    return (
        <AuthCard
            title="Create an account"
            footer={
                <>
                    Already have an account?{' '}
                    <Link href="/login" className="font-medium underline">
                        Sign in
                    </Link>
                </>
            }
        >
            <Form
                action="/register"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="space-y-4"
            >
                {({ errors, processing }) => (
                    <>
                        <TextField
                            label="Name"
                            name="name"
                            autoComplete="name"
                            required
                            autoFocus
                            error={errors.name}
                        />
                        <TextField
                            label="Email"
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            error={errors.email}
                        />
                        <TextField
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password}
                        />
                        <TextField
                            label="Confirm password"
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                        />
                        <Button type="submit" disabled={processing} className="w-full">
                            Create account
                        </Button>
                    </>
                )}
            </Form>
        </AuthCard>
    );
}
