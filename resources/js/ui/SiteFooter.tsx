import { Link, usePage } from '@inertiajs/react';

import type { SharedProps } from './types';

/** (ai) The public pages' footer: copyright, legal links, the checker and the source. One copy for every public page. */
export function SiteFooter() {
    const { name } = usePage<SharedProps>().props;
    const links = [
        { href: '/terms', label: 'Terms' },
        { href: '/privacy', label: 'Privacy' },
        { href: '/contact', label: 'Contact' },
        { href: '/verify', label: 'Verify a copy' },
    ];

    return (
        <footer className="border-t border-line-soft py-6 text-center text-xs text-ink-3">
            <nav aria-label="Site" className="flex flex-wrap justify-center gap-x-3 gap-y-2">
                <span>© 2026 {name} · Prototype</span>
                {links.map((link) => (
                    <Link key={link.href} href={link.href} className="underline hover:text-ink">
                        {link.label}
                    </Link>
                ))}
                <a href="https://github.com/jjrohrer/PrimarilyPaper" className="underline hover:text-ink">
                    Source code
                </a>
            </nav>
        </footer>
    );
}
