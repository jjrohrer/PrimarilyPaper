import { Link } from '@inertiajs/react';

/** (ai) The public pages' footer: copyright, legal links, the checker and the source. One copy for every public page. */
export function SiteFooter() {
    const links = [
        { href: '/terms', label: 'Terms' },
        { href: '/privacy', label: 'Privacy' },
        { href: '/contact', label: 'Contact' },
        { href: '/verify', label: 'Verify a copy' },
    ];

    return (
        <footer className="border-t border-stone-200 py-6 text-center text-xs text-stone-500">
            <nav aria-label="Site" className="flex flex-wrap justify-center gap-x-3 gap-y-1">
                <span>© 2026 PrincipallyPaper · Prototype</span>
                {links.map((link) => (
                    <Link key={link.href} href={link.href} className="underline hover:text-stone-900">
                        {link.label}
                    </Link>
                ))}
                <a href="https://github.com/jjrohrer/PrimarilyPaper" className="underline hover:text-stone-900">
                    Source code
                </a>
            </nav>
        </footer>
    );
}
