import type { ReactNode } from 'react';

import { Badge, WordDiff } from '../ui';
import type { Fingerprint } from '../ui';

/**
 * (ai) The home page's pictures: small, static drawings of the real screens with sample data. They are decoration
 * beside text that says the same thing, so each is hidden from screen readers (the caption beside it is read).
 */

function Check({ className = 'size-3.5' }: { className?: string }) {
    return (
        <svg aria-hidden viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="2" className={className}>
            <path d="M3 8.5l3 3 7-7" strokeLinecap="round" strokeLinejoin="round" />
        </svg>
    );
}

function Cross({ className = 'size-3.5' }: { className?: string }) {
    return (
        <svg aria-hidden viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="2" className={className}>
            <path d="M4 4l8 8M12 4l-8 8" strokeLinecap="round" />
        </svg>
    );
}

/** (ai) A look-alike of a Button inside a picture: drawn, not clickable. */
function FakeButton({ primary = false, children }: { primary?: boolean; children: ReactNode }) {
    return (
        <span
            className={`inline-flex min-h-8 items-center rounded-md px-3 text-xs font-medium ${primary ? 'bg-action text-on-action' : 'bg-surface text-ink ring-1 ring-line'}`}
        >
            {children}
        </span>
    );
}

/** (ai) One picture with its caption: the picture on a paper ground, then a short label, a title and a sentence. */
export function PictureCard({
    tag,
    title,
    children,
    picture,
}: {
    tag: string;
    title: string;
    children: ReactNode;
    picture: ReactNode;
}) {
    return (
        <div className="flex flex-col overflow-hidden rounded-lg border border-line bg-surface">
            <div
                aria-hidden
                className="flex min-h-52 items-center justify-center border-b border-line-soft bg-paper p-5"
            >
                <div className="w-full max-w-sm">{picture}</div>
            </div>
            <div className="p-5">
                <p className="text-xs font-medium text-action">{tag}</p>
                <h3 className="mt-1 text-base font-semibold">{title}</h3>
                <p className="mt-1 text-sm text-ink-2">{children}</p>
            </div>
        </div>
    );
}

export function ShareLinkPicture() {
    return (
        <div className="rounded-lg border border-line bg-surface p-4 shadow-raised">
            <p className="text-sm font-semibold">Send for review</p>
            <div className="mt-3 flex items-center gap-2">
                <span className="min-w-0 flex-1 truncate rounded-md border border-line bg-surface-muted px-2 py-1.5 font-mono text-xs text-ink-2">
                    /review/7f3k-2m9q-x81c
                </span>
                <FakeButton>Copy link</FakeButton>
            </div>
            <p className="mt-3 text-xs text-ink-3">Or send by email. No account needed to review or sign.</p>
        </div>
    );
}

/** (ai) One proposed Change, as the change and layers pictures show it; the live example passes its own. */
export interface ExampleChange {
    other: string;
    section: string;
    before: string;
    from: string;
    to: string;
    after: string;
    reason: string;
}

export const DEFAULT_CHANGE: ExampleChange = {
    other: 'Northwind Logistics',
    section: 'Payment',
    before: 'Customer will pay each invoice within',
    from: '30 days',
    to: '45 days',
    after: 'of receipt.',
    reason: 'our accounts payable runs monthly.',
};

export function ChangePicture({ change = DEFAULT_CHANGE }: { change?: ExampleChange }) {
    return (
        <div className="rounded-lg border border-line bg-surface p-4 text-sm shadow-raised">
            <p className="text-xs text-ink-3">
                {change.other} proposed a Change to {change.section}
            </p>
            <p className="mt-2 font-serif text-base">
                <WordDiff
                    words={[
                        { change: 'same', text: change.before },
                        { change: 'removed', text: change.from },
                        { change: 'added', text: change.to },
                        { change: 'same', text: change.after },
                    ]}
                />
            </p>
            <div className="mt-3 flex flex-wrap items-center gap-2">
                <FakeButton primary>Accept</FakeButton>
                <FakeButton>Decline</FakeButton>
                <span className="text-xs text-ink-3">Reason: {change.reason}</span>
            </div>
        </div>
    );
}

/** (ai) The altered clause with a red caret where the letter went, so it reads as a demonstration, not a typo. */
function MissingLetter({ original, altered }: { original: string; altered: string }) {
    let at = 0;
    while (at < altered.length && original[at] === altered[at]) at++;
    return (
        <>
            {altered.slice(0, at)}
            <span className="font-sans font-semibold text-danger-ink">‸</span>
            {altered.slice(at)}
        </>
    );
}

export function FingerprintPicture({
    clause,
    fingerprint,
    altered,
    alteredFingerprint,
}: {
    clause: string;
    fingerprint: Fingerprint;
    altered: string;
    alteredFingerprint: Fingerprint;
}) {
    return (
        <div className="grid gap-2">
            <div className="rounded-md border border-line bg-surface p-3">
                <p className="font-serif text-sm">{clause}</p>
                <p className="mt-1 font-mono text-xs text-ink-3">sha256 {fingerprint.hash}</p>
                <p className="mt-1 flex items-center gap-1 text-xs font-medium text-success-ink">
                    <Check /> Matches the signed copy
                </p>
            </div>
            <div className="rounded-md border border-line bg-surface p-3">
                <p className="font-serif text-sm">
                    <MissingLetter original={clause} altered={altered} />
                </p>
                <p className="mt-1 font-mono text-xs text-ink-3">sha256 {alteredFingerprint.hash}</p>
                <p className="mt-1 flex items-center gap-1 text-xs font-medium text-danger-ink">
                    <Cross /> One letter missing: a different fingerprint
                </p>
            </div>
        </div>
    );
}

function Fill({ children }: { children: ReactNode }) {
    return (
        <span className="rounded-sm bg-accent-soft px-1.5 font-sans text-xs font-medium whitespace-nowrap text-accent-strong ring-1 ring-accent-line">
            {children}
        </span>
    );
}

/** (ai) A sentence from the standard terms: plain strings are the fixed words, one-item arrays are Cover Page values. */
export type BlankSentence = (string | [string])[];

export const DEFAULT_BLANKS: BlankSentence = [
    'Provider will provide the Cloud Service to ',
    ['Northwind Logistics'],
    ' for the ',
    ['12-month'],
    ' Subscription Period, under the laws of ',
    ['Delaware'],
    '.',
];

export function BlanksPicture({ sentence = DEFAULT_BLANKS }: { sentence?: BlankSentence }) {
    return (
        <div className="rounded-sm border border-line bg-surface p-4 font-serif text-sm leading-7 text-ink-2 shadow-raised">
            {sentence.map((part, index) => (typeof part === 'string' ? part : <Fill key={index}>{part[0]}</Fill>))}
            <p className="mt-3 border-t border-line-soft pt-2 font-sans text-xs leading-4 text-ink-3">
                Values from the Cover Page. The words around them never change.
            </p>
        </div>
    );
}

function PageRow({ label, note, pages }: { label: string; note: string; pages: ('read' | 'new' | 'checked')[] }) {
    const tone = {
        read: 'border-warning-line bg-warning-soft',
        new: 'border-accent bg-accent-soft',
        checked: 'border-line-soft bg-surface',
    };
    return (
        <div>
            <p className="mb-2 flex justify-between gap-2 text-xs">
                <span className="font-medium">{label}</span>
                <span className="text-ink-3">{note}</span>
            </p>
            <div className="grid grid-cols-12 gap-1">
                {pages.map((page, index) => (
                    <span key={index} className={`aspect-[3/4] rounded-sm border ${tone[page]}`} />
                ))}
            </div>
        </div>
    );
}

export function PagesPicture() {
    return (
        <div className="grid gap-4">
            <PageRow label="A marked-up contract" note="24 pages to read" pages={Array(24).fill('read')} />
            <PageRow
                label="On standard terms"
                note="2 to read, 22 checked by fingerprint"
                pages={['new', 'new', ...Array(22).fill('checked')]}
            />
        </div>
    );
}

export function LayersPicture({ change = DEFAULT_CHANGE }: { change?: ExampleChange }) {
    const layer = 'absolute h-24 w-4/5 rounded-md border p-3 text-xs shadow-raised';
    return (
        <div className="relative mx-auto h-48 w-full max-w-xs">
            <div className={`${layer} top-20 left-0 border-line bg-surface-muted`}>
                <p className="absolute bottom-2 left-3 font-medium">
                    Standard terms <span className="font-normal text-ink-3">· locked</span>
                </p>
            </div>
            <div className={`${layer} top-10 left-5 border-line bg-surface`}>
                <p className="absolute bottom-2 left-3 font-medium">
                    Cover Page <span className="font-normal text-ink-3">· your deal</span>
                </p>
            </div>
            <div className={`${layer} top-0 left-10 border-accent-line bg-accent-soft text-accent-strong`}>
                <p className="absolute bottom-2 left-3 font-medium">Changes · these win</p>
            </div>
            <div className="absolute top-2 right-1 w-28 rotate-3 rounded-sm bg-warning-line p-2 text-xs leading-snug text-warning-ink shadow-pop">
                <span className="font-semibold">{change.section}</span> {change.to}, not {change.from}.
            </div>
        </div>
    );
}

/** (ai) Page one of a printout: the Cover Page, both signatures and the fingerprint footer. */
export function PrintoutSheet({ hash }: { hash: string }) {
    const rows = [
        ['Provider', 'Rivera Software LLC'],
        ['Customer', 'Northwind Logistics, Inc.'],
        ['Subscription Period', '12 months from January 6, 2027'],
        ['Fees', '$4,800 per year'],
        ['Governing Law', 'Delaware'],
    ];
    return (
        <div className="rounded-sm border border-line bg-surface p-6 font-serif shadow-raised">
            <p className="font-sans text-xs font-medium text-ink-3">Cloud Service Agreement</p>
            <p className="text-2xl">Cover Page</p>
            <dl className="mt-3 grid grid-cols-[7rem_1fr] border-t border-line-soft text-sm">
                {rows.map(([term, value]) => (
                    <div key={term} className="col-span-2 grid grid-cols-subgrid border-b border-line-soft py-1.5">
                        <dt className="font-sans text-xs text-ink-3">{term}</dt>
                        <dd>{value}</dd>
                    </div>
                ))}
            </dl>
            <p className="mt-3 text-sm text-ink-2">
                This Cover Page incorporates the Common Paper Cloud Service Agreement Standard Terms, version 3.0, with
                the Change on page 2.
            </p>
            <div className="mt-4 grid grid-cols-2 gap-5">
                {[
                    ['Alex Rivera', 'Rivera Software LLC'],
                    ['Jordan Lee', 'Northwind Logistics'],
                ].map(([signer, company]) => (
                    <div key={signer}>
                        <p className="border-b border-ink-3 text-2xl text-signature-ink italic">{signer}</p>
                        <p className="mt-1 font-sans text-xs text-ink-3">
                            {signer}, for {company}
                        </p>
                    </div>
                ))}
            </div>
            <p className="mt-4 flex justify-between gap-3 border-t border-line-soft pt-2 font-mono text-xs text-ink-3">
                <span className="truncate">Fingerprint {hash.slice(0, 8)}…</span>
                <span className="shrink-0">Page 1 of 4</span>
            </p>
        </div>
    );
}

/** (ai) The agreement screen as a signed-in person sees it, drawn with sample data for the hero. */
export function AppPreview({ name, hash }: { name: string; hash: string }) {
    return (
        <figure className="overflow-hidden rounded-t-lg border border-b-0 border-line bg-paper text-left shadow-modal">
            <figcaption className="sr-only">
                The agreement screen for a signed cloud service agreement: the Cover Page, one accepted Change, both
                signatures, and the printout with its verified fingerprint.
            </figcaption>
            <div aria-hidden>
                <div className="flex items-center gap-5 border-b border-line bg-surface px-5 py-2.5 text-sm text-ink-2">
                    <span className="flex items-center gap-1.5 font-semibold text-ink">
                        <span className="inline-block size-2.5 rounded-sm bg-action" />
                        {name}
                    </span>
                    <span className="hidden sm:inline">Agreements</span>
                    <span className="hidden sm:inline">Teams</span>
                    <span className="ml-auto">Alex Rivera</span>
                </div>
                <div className="p-4 sm:p-6">
                    <p className="text-xs text-ink-3">Agreements / Cloud Service Agreement</p>
                    <div className="mt-1 flex flex-wrap items-center gap-2">
                        <p className="mr-2 text-lg font-semibold">Cloud Service Agreement with Northwind Logistics</p>
                        <Badge tone="success">Signed</Badge>
                        <Badge tone="info">1 Change to the standard terms</Badge>
                    </div>
                    <div className="mt-4 grid gap-4 lg:grid-cols-[22rem_1fr]">
                        <div className="grid content-start gap-3">
                            <div className="rounded-lg border border-line bg-surface p-4 text-sm">
                                <p className="mb-2 flex justify-between font-semibold text-ink-2">
                                    Cover Page <span className="text-xs font-normal text-ink-3">5 of 5 filled in</span>
                                </p>
                                <dl className="grid grid-cols-[6.5rem_1fr] gap-x-2 gap-y-1">
                                    <dt className="text-ink-3">Customer</dt>
                                    <dd>Northwind Logistics</dd>
                                    <dt className="text-ink-3">Fees</dt>
                                    <dd>$4,800 per year</dd>
                                    <dt className="text-ink-3">Governing Law</dt>
                                    <dd>Delaware</dd>
                                </dl>
                            </div>
                            <div className="rounded-lg border border-line bg-surface p-4 text-sm">
                                <p className="mb-2 flex justify-between font-semibold text-ink-2">
                                    Changes <span className="text-xs font-normal text-ink-3">From Northwind</span>
                                </p>
                                <p className="font-medium">Payment</p>
                                <WordDiff
                                    words={[
                                        { change: 'removed', text: '30 days' },
                                        { change: 'added', text: '45 days' },
                                    ]}
                                />
                                <p className="mt-2 flex items-center gap-1.5 text-xs text-success-ink">
                                    <Check className="size-3.5" /> Accepted by Alex Rivera
                                </p>
                            </div>
                            <div className="rounded-lg border border-line bg-surface p-4 text-sm">
                                <p className="mb-2 font-semibold text-ink-2">Signatures</p>
                                <p className="flex items-center gap-2">
                                    <Check className="size-3.5 text-success-ink" /> Alex Rivera
                                </p>
                                <p className="flex items-center gap-2">
                                    <Check className="size-3.5 text-success-ink" /> Jordan Lee
                                </p>
                            </div>
                        </div>
                        <div className="relative hidden rounded-lg bg-surface-muted p-5 lg:block">
                            <PrintoutSheet hash={hash} />
                            <span className="absolute top-3 right-3 inline-flex items-center gap-1.5 rounded-md bg-success-soft px-2.5 py-1 text-sm font-medium text-success-ink shadow-pop ring-1 ring-success-line">
                                <Check /> Verified
                            </span>
                        </div>
                    </div>
                </div>
            </div>
        </figure>
    );
}
