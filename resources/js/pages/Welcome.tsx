import { Head, Link, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';

import {
    AppPreview,
    BlanksPicture,
    ChangePicture,
    FingerprintPicture,
    LayersPicture,
    PagesPicture,
    PictureCard,
    ShareLinkPicture,
} from '../marketing/pictures';
import { LiveExample, Payoff, SCENARIOS, useScrollStep } from '../marketing/ScrollDemo';
import { LinkButton, SiteFooter, Wordmark } from '../ui';
import type { Fingerprint, SharedProps } from '../ui';

interface Props {
    sample_clause: string;
    fingerprint: Fingerprint;
    altered_clause: string;
    altered_fingerprint: Fingerprint;
}

/**
 * (ai) The home page (JJ, 2026-12-12; mockups in the design language artifact, "Home page", round 3). Three messages,
 * one per headline: the real deal (professional, plain on purpose, proof on every page), a breeze (easy for both
 * sides), and time well spent (care, not hours). The software works with any contract; standard forms are the
 * fast way in. The color bands, the blue key phrase, and the larger headlines are home-page-only exceptions JJ approved.
 */
export default function Welcome({ sample_clause, fingerprint, altered_clause, altered_fingerprint }: Props) {
    const { viewer, name } = usePage<SharedProps>().props;
    const start = viewer ? '/templates' : '/register';
    const formLink = (slug: string | null) =>
        slug === null ? start : viewer ? `/templates/${slug}` : `/register?template=${slug}`;

    // (ai) The live example starts on the NDA so the server and browser render the same page, then picks one at random.
    const [example, setExample] = useState(SCENARIOS[0]);
    useEffect(() => setExample(SCENARIOS[Math.floor(Math.random() * SCENARIOS.length)]), []);
    const track = useRef<HTMLDivElement>(null);
    const step = useScrollStep(track, example.steps.length);
    const choose = (key: string) => setExample(SCENARIOS.find((each) => each.key === key) ?? SCENARIOS[0]);

    return (
        <div className="home-palette min-h-screen bg-surface text-ink">
            <Head title="Elegant contract software" />

            <div className="home-band-pale">
                <header className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-x-6 gap-y-3 px-4 py-5 sm:px-6">
                    <Wordmark />
                    <nav aria-label="Main" className="flex flex-wrap items-center gap-x-5 gap-y-2 text-sm text-ink-2">
                        <a href="#how-it-works" className="hover:text-ink">
                            How it works
                        </a>
                        <a href="#pricing" className="hover:text-ink">
                            Pricing
                        </a>
                        <Link href="/verify" className="hover:text-ink">
                            Verify a document
                        </Link>
                        {viewer ? (
                            <Link href="/agreements" className="font-medium text-ink underline">
                                Your agreements
                            </Link>
                        ) : (
                            <>
                                <Link href="/login" className="hover:text-ink">
                                    Sign in
                                </Link>
                                <LinkButton href="/register">Start an agreement</LinkButton>
                            </>
                        )}
                    </nav>
                </header>

                <section className="mx-auto max-w-6xl px-4 pt-10 pb-16 text-center sm:px-6 sm:pt-16">
                    <a
                        href="#how-it-works"
                        className="inline-flex items-center gap-1.5 rounded-full bg-surface/70 px-3 py-1 text-sm text-ink-2 ring-1 ring-accent-line hover:text-ink"
                    >
                        <span className="font-semibold text-accent">Plain on purpose</span>
                        <span className="hidden sm:inline">· Optimized for early builders</span>
                        <span aria-hidden>→</span>
                    </a>
                    <h1 className="mx-auto mt-6 max-w-5xl text-2xl font-semibold tracking-tight text-balance min-[400px]:text-3xl sm:text-5xl lg:text-6xl">
                        Elegant contract software. <span className="text-accent">Ready for real humans.</span> From your
                        first contract to your hundredth.
                    </h1>
                    <p className="mx-auto mt-5 max-w-2xl text-lg text-ink-2">
                        Your idea might still be on a napkin, but your agreements can be solid. Start from published,
                        lawyer-written standards, sign in minutes, and get back to building. Written so you can start
                        before you have a lawyer, and easy to hand to one when you do.
                    </p>
                    <div className="mt-8 flex flex-wrap items-center justify-center gap-x-6 gap-y-3">
                        <LinkButton href={start} size="large">
                            Start an agreement
                        </LinkButton>
                    </div>
                    <p className="mt-5 text-sm text-ink-3">
                        Optimized for indie developers, small teams, and early startups.
                    </p>

                    <div className="mt-12">
                        <AppPreview name={name} hash={fingerprint.hash} />
                    </div>
                </section>
            </div>

            <main>
                <section id="forms" className="mx-auto max-w-6xl scroll-mt-4 px-4 pt-20 sm:px-6">
                    <BigHeading lead="The contract for" accent="the moment you're in." />
                    <p className="mx-auto mt-3 max-w-2xl text-center text-lg text-ink-2">
                        Most early deals run on standard terms. Pick the moment and start from the form made for it.
                    </p>
                    <ul className="mt-10 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        {MOMENTS.map((moment) => (
                            <li
                                key={moment.title}
                                className="flex flex-col rounded-lg border border-line bg-surface p-5"
                            >
                                <p className="text-lg font-semibold">{moment.title}</p>
                                <p className="mt-1 text-sm text-ink-2">{moment.text}</p>
                                <ul className="mt-4 flex flex-wrap gap-1.5">
                                    {moment.forms.map(([form, slug]) => (
                                        <li key={form}>
                                            <Link
                                                href={formLink(slug)}
                                                className="inline-block rounded-sm bg-accent-soft px-2 py-0.5 text-xs font-medium text-accent-strong ring-1 ring-accent-line hover:underline"
                                            >
                                                {form}
                                            </Link>
                                        </li>
                                    ))}
                                </ul>
                                <Link
                                    href={formLink(moment.forms[0][1])}
                                    className="mt-auto pt-4 text-sm font-medium text-action hover:underline"
                                >
                                    {moment.action} →
                                </Link>
                            </li>
                        ))}
                    </ul>
                </section>

                <section id="how-it-works" className="mx-auto max-w-6xl scroll-mt-4 px-4 pt-20 sm:px-6">
                    <BigHeading lead="Easy to send. Easy to read." accent="Easy to sign." />
                    <p className="mx-auto mt-3 max-w-2xl text-center text-lg text-ink-2">
                        The people you&apos;re signing with open a link, read only what&apos;s new, and sign.
                    </p>

                    <div className="mt-14 grid gap-x-10 lg:grid-cols-[minmax(0,1fr)_22rem]">
                        <aside className="self-start lg:sticky lg:top-6 lg:col-start-2 lg:row-start-1">
                            <LiveExample scenario={example} step={step} onChoose={choose} />
                        </aside>
                        <div ref={track} className="min-w-0 lg:col-start-1 lg:row-start-1">
                            <h3 className="mt-8 text-2xl lg:mt-0 font-semibold tracking-tight">
                                From draft to signed copy
                            </h3>
                            <p className="mt-1 text-ink-2">
                                You, your advisor or reviewers, and the people you&apos;re signing with all read the
                                same text.
                            </p>
                            <ol className="mt-6 grid gap-8 sm:grid-cols-2">
                                {STEPS.map((step, index) => (
                                    <li key={step.title}>
                                        <span
                                            aria-hidden
                                            className="grid size-8 place-items-center rounded-full border border-line-strong text-sm font-semibold"
                                        >
                                            {index + 1}
                                        </span>
                                        <p className="mt-4 font-semibold">{step.title}</p>
                                        <p className="mt-1">
                                            <WhoTag who={step.who} />
                                        </p>
                                        <p className="mt-2 text-sm text-ink-2">{step.text}</p>
                                    </li>
                                ))}
                            </ol>

                            <h3 className="mt-16 text-2xl font-semibold tracking-tight">With any contract</h3>
                            <p className="mt-1 text-ink-2">Whether you bring your own or start from a standard.</p>
                            <div className="mt-6 grid gap-4 md:grid-cols-2">
                                <PictureCard
                                    tag="Easy to share"
                                    title="Send a link, or an email"
                                    picture={<ShareLinkPicture />}
                                >
                                    Share for review over email, chat, or text. The other side opens the agreement in a
                                    browser.
                                </PictureCard>
                                <PictureCard
                                    tag="Easy to agree"
                                    title="Changes you accept or decline"
                                    picture={<ChangePicture change={example.change} />}
                                >
                                    The other side proposes Changes with reasons. Nothing changes until you accept.
                                </PictureCard>
                                <PictureCard
                                    tag="See for yourself"
                                    title="Proof on every page"
                                    picture={
                                        <FingerprintPicture
                                            clause={sample_clause}
                                            fingerprint={fingerprint}
                                            altered={altered_clause}
                                            alteredFingerprint={altered_fingerprint}
                                        />
                                    }
                                >
                                    Change one character and the fingerprint changes. Check any copy here, or with tools
                                    that come with every Mac and PC.
                                </PictureCard>
                            </div>

                            <h3 className="mt-16 text-2xl font-semibold tracking-tight">With a standard form</h3>
                            <p className="mt-1 text-ink-2">Published terms do most of the work for you.</p>
                            <div className="mt-6 grid gap-4 md:grid-cols-2">
                                <PictureCard
                                    tag="Less to write"
                                    title="The words stay, the blanks change"
                                    picture={<BlanksPicture sentence={example.blanks} />}
                                >
                                    Fill in the Cover Page, and each value appears wherever the terms use it.
                                </PictureCard>
                                <PictureCard
                                    tag="Less to read"
                                    title="2 pages to read, not 24"
                                    picture={<PagesPicture />}
                                >
                                    The standard terms are checked by fingerprint. Only what&apos;s new needs reading.
                                </PictureCard>
                                <PictureCard
                                    tag="Changes you can see"
                                    title="Three layers: the top one wins"
                                    picture={<LayersPicture change={example.slug ? example.change : undefined} />}
                                >
                                    Nobody edits the standard. Changes sit on top, each pinned to a section.
                                </PictureCard>
                            </div>
                        </div>
                    </div>
                </section>

                <section className="home-band-blue mt-20 py-20">
                    <div className="mx-auto max-w-6xl px-4 sm:px-6">
                        <div className="home-on-color">
                            <BigHeading lead="Give contracts the care they deserve," accent="and not a minute more." />
                            <p className="mx-auto mt-3 max-w-2xl text-center text-lg text-ink-2">
                                An NDA shouldn&apos;t cost $4,000. Most early agreements are routine: spend your time on
                                the product, and save your lawyer for the deals that need one.
                            </p>
                        </div>
                        <div className="mt-10 grid gap-4 md:grid-cols-2">
                            <Way
                                title="Start from a standard form"
                                badge="Fastest"
                                text="Published, lawyer-written terms from Common Paper: NDA, pilot, cloud service, data processing, and more."
                                good={[
                                    'Most of the drafting is already done: fill in one Cover Page.',
                                    "Terms bigger customers' lawyers often already know.",
                                ]}
                                mind={[
                                    'Covers common deals, not every deal.',
                                    'The standard terms are never edited. Your changes sit on top, each pinned to a section.',
                                ]}
                                action={
                                    <LinkButton href={start} size="large">
                                        Browse standard forms
                                    </LinkButton>
                                }
                            />
                            <Way
                                title="Bring your own, or start blank"
                                text="Paste or upload any agreement, or start from a blank page. Numbering and cross-references are handled for you."
                                good={['Any deal, in your own words.', 'Works with the agreements you already use.']}
                                mind={['Every clause needs review by both sides.']}
                                action={
                                    <LinkButton href={start} size="large" variant="secondary">
                                        Start blank or bring your own
                                    </LinkButton>
                                }
                            />
                        </div>
                    </div>
                </section>

                <section id="pricing" className="home-band-pale scroll-mt-4 py-20">
                    <div className="mx-auto max-w-6xl px-4 sm:px-6">
                        <BigHeading lead="Simple pricing." accent="Free to start." />
                        <div className="mx-auto mt-10 grid max-w-4xl gap-4 sm:grid-cols-2">
                            <Plan
                                name="Free"
                                price="$0"
                                note="for your first 5 agreements"
                                lines={[
                                    'Every standard form, or your own contract',
                                    'Review and signing by link',
                                    'Verified copies with a fingerprint on every page',
                                ]}
                            />
                            <Plan
                                name="Unlimited"
                                price="$10"
                                note="per month, after your first 5"
                                lines={['Everything in Free', 'As many agreements as you need', 'Cancel any time']}
                            />
                        </div>
                        <p className="mt-6 text-center text-ink-2">The people you sign with never pay.</p>
                        <p className="mt-1 text-center text-sm text-ink-3">
                            An agreement counts when you send it for signature. Everything is free during the preview;
                            paid plans start when billing launches.
                        </p>
                        <div className="mt-6 flex justify-center">
                            <LinkButton href={start} size="large">
                                Start free
                            </LinkButton>
                        </div>
                    </div>
                </section>

                <div className="px-4 sm:px-6">
                    <Payoff scenario={example} href={formLink(example.slug)} />
                </div>

                <section className="home-band-dark home-on-color mt-20 py-24 text-center">
                    <div className="mx-auto max-w-6xl px-4 sm:px-6">
                        <BigHeading lead="Your first agreement," accent="signed this week." />
                        <p className="mx-auto mt-4 max-w-xl text-lg text-ink-2">
                            Start from terms your customer&apos;s lawyer may already know, and keep a copy anyone can
                            check.
                        </p>
                        <div className="mt-8 flex justify-center">
                            <LinkButton href={start} size="large">
                                Start an agreement
                            </LinkButton>
                        </div>
                        <Link href="/verify" className="mt-5 inline-block text-sm text-ink-2 underline hover:text-ink">
                            Received an agreement? Verify a document
                        </Link>
                    </div>
                </section>
            </main>

            <SiteFooter />
        </div>
    );
}

const MOMENTS: { title: string; text: string; forms: [string, string | null][]; action: string }[] = [
    {
        title: 'Before the first demo',
        text: 'Talk freely with a prospect, partner, or investor.',
        forms: [['Mutual NDA', 'common-paper-mutual-nda']],
        action: 'Start an NDA',
    },
    {
        title: 'Trying it out together',
        text: 'A trial run with early customers, with room for their feedback.',
        forms: [
            ['Pilot Agreement', 'common-paper-pilot-agreement'],
            ['Design Partner Agreement', 'common-paper-design-partner-agreement'],
        ],
        action: 'Start a pilot',
    },
    {
        title: 'Your first paying customer',
        text: 'Subscription, uptime, and license terms for what you sell.',
        forms: [
            ['Cloud Service Agreement', 'common-paper-cloud-service-agreement'],
            ['Service Level Agreement', 'common-paper-service-level-agreement'],
            ['Software License', 'common-paper-software-license-agreement'],
        ],
        action: 'Start a customer agreement',
    },
    {
        title: "A bigger customer's checklist",
        text: 'When their security or legal team sends a list. Each one works alongside your main customer agreement.',
        forms: [
            ['Data Processing Agreement', 'common-paper-data-processing-agreement'],
            ['AI Addendum', 'common-paper-ai-addendum'],
            ['Business Associate Agreement', 'common-paper-business-associate-agreement'],
        ],
        action: 'Start a data processing agreement',
    },
    {
        title: 'Client work and collaborators',
        text: 'Freelance projects, contractors, and partners.',
        forms: [
            ['Professional Services', 'common-paper-professional-services-agreement'],
            ['Independent Contractor', 'common-paper-independent-contractor-agreement'],
            ['Partnership', 'common-paper-partnership-agreement'],
        ],
        action: 'Start a Professional Services Agreement',
    },
    {
        title: 'Something else',
        text: 'Bring your own contract, or start from a blank page.',
        forms: [
            ['Your own contract', null],
            ['Blank', null],
        ],
        action: 'Start blank or bring your own',
    },
];

type Who = 'you' | 'advisor' | 'other' | 'everyone';

const STEPS: { who: Who; title: string; text: string }[] = [
    { who: 'you', title: 'Choose a starting point', text: 'A published standard form, or your own contract.' },
    {
        who: 'advisor',
        title: 'Complete the Cover Page',
        text: 'Names, dates, and deal terms go on one page. The standard terms stay word for word.',
    },
    {
        who: 'other',
        title: 'Review and propose Changes',
        text: 'The people you are signing with, and their advisors, read the same text and propose Changes. You accept or decline each one.',
    },
    {
        who: 'everyone',
        title: 'Sign and keep the same copy',
        text: 'Each signer signs from their own emailed link. The signed copy records who signed, for whom, and when, with the fingerprint on every page.',
    },
];

function WhoTag({ who }: { who: Who }) {
    const [label, tone] = {
        you: ['You', 'bg-accent-soft text-accent-strong ring-accent-line'],
        advisor: ['You, with your advisor or reviewers', 'bg-accent-soft text-accent-strong ring-accent-line'],
        other: ['The other side', 'bg-warning-soft text-warning-ink ring-warning-line'],
        everyone: ['Everyone who signs', 'bg-success-soft text-success-ink ring-success-line'],
    }[who];
    return <span className={`inline-flex rounded-full px-2 py-0.5 text-xs font-medium ring-1 ${tone}`}>{label}</span>;
}

/** (ai) A home-page headline, centered, with its key phrase in the accent blue (an approved home-page exception). */
function BigHeading({ lead, accent }: { lead: string; accent: string }) {
    return (
        <h2 className="mx-auto max-w-4xl text-center text-3xl font-semibold tracking-tight text-balance sm:text-4xl lg:text-5xl">
            {lead} <span className="text-accent">{accent}</span>
        </h2>
    );
}

function Plan({ name, price, note, lines }: { name: string; price: string; note: string; lines: string[] }) {
    return (
        <div className="rounded-lg border border-line bg-surface p-6">
            <h3 className="text-lg font-semibold">{name}</h3>
            <p className="mt-2">
                <span className="text-4xl font-semibold tracking-tight">{price}</span>{' '}
                <span className="text-ink-2">{note}</span>
            </p>
            <ul className="mt-4 space-y-1.5 text-sm text-ink-2">
                {lines.map((line) => (
                    <li key={line} className="flex gap-2">
                        <span aria-hidden className="font-semibold text-success-ink">
                            +
                        </span>
                        {line}
                    </li>
                ))}
            </ul>
        </div>
    );
}

function Way({
    title,
    badge,
    text,
    good,
    mind,
    action,
}: {
    title: string;
    badge?: string;
    text: string;
    good: string[];
    mind: string[];
    action: ReactNode;
}) {
    return (
        <div
            className={`flex flex-col rounded-lg border bg-surface p-6 ${badge ? 'border-accent-line ring-4 ring-accent-soft' : 'border-line'}`}
        >
            <h3 className="flex flex-wrap items-center gap-2 text-xl font-semibold">
                {title}
                {badge && (
                    <span className="rounded-sm bg-info-soft px-1.5 py-0.5 text-xs font-medium text-info-ink ring-1 ring-info-line">
                        {badge}
                    </span>
                )}
            </h3>
            <p className="mt-1 text-ink-2">{text}</p>
            <p className="mt-4 text-xs font-medium text-ink-3">Good for</p>
            <ul className="mt-1 space-y-1.5 text-sm text-ink-2">
                {good.map((line) => (
                    <li key={line} className="flex gap-2">
                        <span aria-hidden className="font-semibold text-success-ink">
                            +
                        </span>
                        {line}
                    </li>
                ))}
            </ul>
            <p className="mt-4 text-xs font-medium text-ink-3">Keep in mind</p>
            <ul className="mt-1 space-y-1.5 text-sm text-ink-2">
                {mind.map((line) => (
                    <li key={line} className="flex gap-2">
                        <span aria-hidden className="font-semibold text-ink-3">
                            –
                        </span>
                        {line}
                    </li>
                ))}
            </ul>
            <div className="mt-auto pt-6">{action}</div>
        </div>
    );
}
