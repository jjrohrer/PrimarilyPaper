import type { ReactNode } from 'react';

/** (ai) A link to another site, opened in a new tab: it says so, visibly (↗) and to screen readers (A11Y-22). */
export function ExternalLink({ href, children }: { href: string; children: ReactNode }) {
    return (
        <a href={href} target="_blank" rel="noreferrer" className="underline">
            {children}
            <span aria-hidden> ↗</span>
            <span className="sr-only"> (opens in a new tab)</span>
        </a>
    );
}
