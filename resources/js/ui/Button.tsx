import { Link } from '@inertiajs/react';
import type { ButtonHTMLAttributes, ReactNode, Ref } from 'react';

type Variant = 'primary' | 'secondary' | 'danger';

const variants: Record<Variant, string> = {
    primary: 'bg-stone-900 text-white hover:bg-stone-700',
    secondary: 'bg-white text-stone-900 ring-1 ring-stone-300 hover:bg-stone-100',
    danger: 'bg-white text-red-700 ring-1 ring-red-300 hover:bg-red-50',
};

const shape = 'inline-flex items-center justify-center rounded-md px-3 py-1.5 text-sm font-medium';

/** (ai) The only button. Primary for the one main action on a screen; danger for anything destructive. */
export function Button({
    variant = 'primary',
    className = '',
    ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: Variant; ref?: Ref<HTMLButtonElement> }) {
    return <button {...props} className={`${shape} disabled:opacity-50 ${variants[variant]} ${className}`} />;
}

/** (ai) A link that looks like a Button, for actions that go to another page (sign up, sign in). */
export function LinkButton({
    href,
    variant = 'primary',
    children,
}: {
    href: string;
    variant?: Exclude<Variant, 'danger'>;
    children: ReactNode;
}) {
    return (
        <Link href={href} className={`${shape} ${variants[variant]}`}>
            {children}
        </Link>
    );
}
