import { Form, Link } from '@inertiajs/react';

import { AuthCard, Button, TextField } from '../../../ui';

export default function Login() {
    return (
        <AuthCard
            title="Sign in"
            footer={
                <>
                    New here?{' '}
                    <Link href="/register" className="font-medium underline">
                        Create an account
                    </Link>
                </>
            }
        >
            <Form action="/login" method="post" resetOnError={['password']} className="space-y-4">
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
                        <TextField
                            label="Password"
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />
                        <label className="flex items-center gap-2 text-sm">
                            <input type="checkbox" name="remember" value="1" /> Remember me
                        </label>
                        <div className="flex items-center justify-between">
                            <Link href="/forgot-password" className="text-sm underline">
                                Forgot password?
                            </Link>
                            <Button type="submit" disabled={processing}>
                                Sign in
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        </AuthCard>
    );
}
