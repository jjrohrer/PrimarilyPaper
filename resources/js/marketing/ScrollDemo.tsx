import { useEffect, useState, type ReactNode, type RefObject } from 'react';

import { LinkButton, Select, TextButton, WordDiff } from '../ui';
import type { BlankSentence, ExampleChange } from './pictures';

/**
 * (ai) Phase 2 of the home page (JJ, 2026-12-12; HomeV3 in the design language artifact): a live example beside
 * "Easy to send…" whose steps follow the visitor's scroll, and a payoff that counts from their arrival. Front end
 * only: nothing is saved or sent. Minutes are estimates of hands-on time until real test runs replace them.
 */

type Screen = 'find' | 'paste' | 'cover' | 'send' | 'review' | 'change' | 'accept' | 'sign' | 'verify';

export interface Scenario {
    key: string;
    label: string;
    noun: string;
    slug: string | null;
    other: string;
    /** (ai) Calendar time from start to signed, read after "Start to signed:"; mostly waiting on the other side. */
    elapsed: string;
    fields: [string, string][];
    change?: ExampleChange;
    /** (ai) For the blanks card; standard forms only. */
    blanks?: BlankSentence;
    steps: { text: string; minutes: number; screen: Screen }[];
}

const OTHER = 'Northwind Logistics';

export const SCENARIOS: Scenario[] = [
    {
        key: 'nda',
        label: 'Mutual NDA',
        noun: 'NDA',
        slug: 'common-paper-mutual-nda',
        other: OTHER,
        elapsed: 'often the same day, once they reply',
        blanks: [
            'The Recipient will protect Confidential Information for ',
            ['1 year'],
            ' after the ',
            ['Effective Date'],
            ', under the laws of ',
            ['Delaware'],
            '.',
        ],
        fields: [
            ['Purpose', 'Evaluating a pilot'],
            ['NDA Term', '1 year'],
            ['Governing Law', 'Delaware'],
        ],
        steps: [
            { text: 'Choose the Mutual NDA', minutes: 0.3, screen: 'find' },
            { text: 'Fill in the Cover Page', minutes: 1.2, screen: 'cover' },
            { text: `Send a link to ${OTHER}`, minutes: 0.5, screen: 'send' },
            { text: 'They review it: no Changes', minutes: 0, screen: 'review' },
            { text: 'Everyone signs', minutes: 0, screen: 'sign' },
            { text: 'A verified copy for each side', minutes: 0, screen: 'verify' },
        ],
    },
    {
        key: 'pilot',
        label: 'Pilot Agreement',
        noun: 'pilot agreement',
        slug: 'common-paper-pilot-agreement',
        other: OTHER,
        elapsed: 'a few days, mostly waiting on their reply',
        blanks: [
            'The pilot runs for ',
            ['60 days'],
            ' for a fee of ',
            ['$2,000'],
            ', under the laws of ',
            ['Delaware'],
            '.',
        ],
        fields: [
            ['Pilot Period', '60 days'],
            ['Fees', '$2,000'],
            ['Governing Law', 'Delaware'],
        ],
        change: {
            other: OTHER,
            section: 'Pilot Period',
            before: 'The pilot runs for',
            from: '60 days',
            to: '90 days',
            after: 'from the Effective Date.',
            reason: 'our team needs a full quarter to evaluate.',
        },
        steps: [
            { text: 'Choose the Pilot Agreement', minutes: 0.3, screen: 'find' },
            { text: 'Cover Page: 60-day pilot, $2,000', minutes: 2.2, screen: 'cover' },
            { text: `Send a link to ${OTHER}`, minutes: 0.5, screen: 'send' },
            { text: 'They propose a Change: 90 days', minutes: 0, screen: 'change' },
            { text: 'You read it and accept', minutes: 2, screen: 'accept' },
            { text: 'Everyone signs', minutes: 0, screen: 'sign' },
            { text: 'A verified copy for each side', minutes: 0, screen: 'verify' },
        ],
    },
    {
        key: 'dpa',
        label: 'Data Processing Agreement',
        noun: 'data processing agreement',
        slug: 'common-paper-data-processing-agreement',
        other: "Northwind's legal team",
        elapsed: 'about a week, mostly waiting on their legal team',
        blanks: [
            'Processor will process ',
            ['contact details'],
            ' and store it in the ',
            ['United States'],
            ', using the Subprocessors listed on ',
            ['page 3'],
            '.',
        ],
        fields: [
            ['Personal data', 'Contact details'],
            ['Subprocessors', 'Listed on page 3'],
            ['Data location', 'United States'],
        ],
        change: {
            other: "Northwind's counsel",
            section: 'Breach notice',
            before: 'Processor will notify Customer of a Security Breach within',
            from: '72 hours',
            to: '48 hours',
            after: 'of discovery.',
            reason: 'our security policy requires 48 hours.',
        },
        steps: [
            { text: 'Choose the Data Processing Agreement', minutes: 0.3, screen: 'find' },
            { text: 'Cover Page: data, subprocessors, location', minutes: 3.5, screen: 'cover' },
            { text: "Send a link to Northwind's counsel", minutes: 0.5, screen: 'send' },
            { text: 'Their counsel proposes a Change: 48 hours', minutes: 0, screen: 'change' },
            { text: 'You read it and accept', minutes: 2, screen: 'accept' },
            { text: 'Everyone signs', minutes: 0, screen: 'sign' },
            { text: 'A verified copy for each side', minutes: 0, screen: 'verify' },
        ],
    },
    {
        key: 'own',
        label: 'Your own contract',
        noun: 'contract',
        slug: null,
        other: 'Harbor Dental Group',
        elapsed: 'one to two weeks, mostly back and forth',
        fields: [
            ['Client', 'Harbor Dental Group'],
            ['Project', 'Booking app, phase 1'],
            ['Fee', '$18,000'],
        ],
        change: {
            other: 'Harbor Dental Group',
            section: 'Payment',
            before: 'Client will pay the Fee',
            from: 'on delivery',
            to: 'in two milestones',
            after: 'as set out in Schedule A.',
            reason: 'we budget by quarter.',
        },
        steps: [
            { text: 'Paste in your consulting agreement', minutes: 2, screen: 'paste' },
            { text: 'Fill in the client and the fee', minutes: 1, screen: 'cover' },
            { text: 'Send a link to Harbor Dental Group', minutes: 0.5, screen: 'send' },
            { text: 'A round of Changes, back and forth', minutes: 0, screen: 'change' },
            { text: 'You read them and agree', minutes: 16.5, screen: 'accept' },
            { text: 'Everyone signs', minutes: 0, screen: 'sign' },
            { text: 'A verified copy for each side', minutes: 0, screen: 'verify' },
        ],
    },
];

export function handsOn(scenario: Scenario) {
    return Math.round(scenario.steps.reduce((sum, step) => sum + step.minutes, 0));
}

/**
 * (ai) Which step the visitor has scrolled to: -1 before the tracked column reaches the middle of the screen,
 * steps.length once its end has passed it.
 */
export function useScrollStep(track: RefObject<HTMLElement | null>, count: number) {
    const [step, setStep] = useState(-1);
    useEffect(() => {
        const update = () => {
            const box = track.current?.getBoundingClientRect();
            if (!box || box.height === 0) return;
            const progress = (window.innerHeight * 0.6 - box.top) / box.height;
            setStep(Math.max(-1, Math.min(count, Math.floor(progress * (count + 1)) - 1)));
        };
        update();
        window.addEventListener('scroll', update, { passive: true });
        window.addEventListener('resize', update);
        return () => {
            window.removeEventListener('scroll', update);
            window.removeEventListener('resize', update);
        };
    }, [track, count]);
    return step;
}

function minutes(value: number) {
    if (value === 0) return '';
    return value < 1 ? '<1 min' : `${Math.round(value)} min`;
}

export function LiveExample({
    scenario,
    step,
    onChoose,
}: {
    scenario: Scenario;
    step: number;
    onChoose: (key: string) => void;
}) {
    const total = handsOn(scenario);
    const spent = Math.round(scenario.steps.slice(0, Math.max(0, step)).reduce((sum, each) => sum + each.minutes, 0));
    const current = scenario.steps[Math.min(step, scenario.steps.length - 1)];
    const next = SCENARIOS[(SCENARIOS.indexOf(scenario) + 1) % SCENARIOS.length];

    return (
        <section
            aria-label="Live example"
            className="overflow-hidden rounded-lg border border-line bg-surface shadow-pop"
        >
            <div className="border-b border-line-soft px-4 py-3">
                <p className="text-xs font-medium text-ink-3">Live example · not saved</p>
                <div className="mt-1 flex flex-wrap items-center justify-between gap-x-3 gap-y-1">
                    <Select
                        label="Example"
                        labelHidden
                        compact
                        value={scenario.key}
                        onChange={(event) => onChoose(event.target.value)}
                    >
                        {SCENARIOS.map((each) => (
                            <option key={each.key} value={each.key}>
                                {each.label}
                            </option>
                        ))}
                    </Select>
                    <TextButton className="text-sm" onClick={() => onChoose(next.key)}>
                        Another example
                    </TextButton>
                </div>
                <p className="mt-1 text-xs text-ink-3">Rivera Software → {scenario.other}</p>
            </div>

            <div
                className="relative hidden h-48 overflow-hidden border-b border-line-soft bg-paper lg:block"
                aria-hidden
            >
                {(['find', 'paste', 'cover', 'send', 'review', 'change', 'accept', 'sign', 'verify'] as Screen[]).map(
                    (screen) => (
                        <div
                            key={screen}
                            className={`absolute inset-3 transition duration-300 motion-reduce:transition-none ${current?.screen === screen && step < scenario.steps.length ? 'opacity-100' : 'translate-y-1.5 opacity-0'}`}
                        >
                            <MiniScreen screen={screen} scenario={scenario} />
                        </div>
                    ),
                )}
                <div
                    className={`absolute inset-3 grid place-items-center text-center text-sm text-ink-3 transition duration-300 motion-reduce:transition-none ${step < 0 ? 'opacity-100' : 'opacity-0'}`}
                >
                    The steps follow as you read.
                </div>
                <div
                    className={`absolute inset-3 transition duration-300 motion-reduce:transition-none ${step >= scenario.steps.length ? 'opacity-100' : 'opacity-0'}`}
                >
                    <MiniScreen screen="verify" scenario={scenario} />
                </div>
            </div>

            <ol className="px-4 py-2.5">
                {scenario.steps.map((each, index) => {
                    const state = index < step ? 'done' : index === step ? 'current' : 'later';
                    return (
                        <li
                            key={each.text}
                            aria-current={state === 'current' ? 'step' : undefined}
                            className={`grid grid-cols-[1.25rem_1fr_auto] items-center gap-2 py-1 text-sm ${state === 'done' ? 'text-ink-2' : state === 'current' ? 'font-medium text-ink' : 'text-ink-3'}`}
                        >
                            <span
                                aria-hidden
                                className={`size-3.5 rounded-full border-2 ${state === 'done' ? 'border-success-ink bg-success-ink' : state === 'current' ? 'border-accent ring-3 ring-accent-soft' : 'border-line'}`}
                            />
                            {each.text}
                            <span className="font-mono text-xs text-ink-3">{minutes(each.minutes)}</span>
                        </li>
                    );
                })}
            </ol>

            <div className="grid gap-0.5 border-t border-line-soft px-4 py-2.5 text-xs text-ink-3">
                <p>
                    Your time: <b className="font-semibold text-ink tabular-nums">{spent}</b> of about {total} minutes
                    (estimate)
                </p>
                <p>Start to signed: {scenario.elapsed}</p>
            </div>
        </section>
    );
}

function Mini({ children, selected = false }: { children: ReactNode; selected?: boolean }) {
    return (
        <div
            className={`rounded-md border border-line bg-surface px-3 py-2 text-xs leading-5 ${selected ? 'ring-2 ring-accent' : ''}`}
        >
            {children}
        </div>
    );
}

function MiniScreen({ screen, scenario }: { screen: Screen; scenario: Scenario }) {
    const change = scenario.change;
    switch (screen) {
        case 'find':
            return (
                <div className="grid gap-1.5">
                    {['Mutual NDA', 'Pilot Agreement', 'Data Processing Agreement', 'Cloud Service Agreement']
                        .sort((a) => (a === scenario.label ? -1 : 0))
                        .slice(0, 3)
                        .map((form) => (
                            <Mini key={form} selected={form === scenario.label}>
                                <span className="font-semibold">{form}</span>
                                <span className="text-ink-3"> · Common Paper</span>
                            </Mini>
                        ))}
                </div>
            );
        case 'paste':
            return (
                <Mini>
                    <p className="font-semibold">Consulting Agreement</p>
                    <p className="text-ink-3">Pasted: 14 sections, numbered 1 to 14. 6 cross-references linked.</p>
                </Mini>
            );
        case 'cover':
            return (
                <Mini>
                    <p className="mb-1 font-semibold">{scenario.slug ? 'Cover Page' : 'Details'}</p>
                    {scenario.fields.map(([term, value]) => (
                        <p key={term} className="grid grid-cols-[6.5rem_1fr] border-b border-line-soft py-0.5">
                            <span className="text-ink-3">{term}</span>
                            {value}
                        </p>
                    ))}
                </Mini>
            );
        case 'send':
            return (
                <Mini>
                    <p className="font-semibold">Send for review</p>
                    <p className="mt-1 flex gap-2">
                        <span className="flex-1 truncate rounded-sm border border-line bg-surface-muted px-2 font-mono">
                            /review/7f3k-2m9q-x81c
                        </span>
                        <span className="font-medium text-success-ink">Copied</span>
                    </p>
                    <p className="mt-1 text-ink-3">No account needed to review or sign.</p>
                </Mini>
            );
        case 'review':
            return (
                <Mini>
                    <p className="font-semibold">{scenario.other} reviewed the agreement</p>
                    <p className="text-success-ink">No Changes proposed. Ready to sign.</p>
                </Mini>
            );
        case 'change':
        case 'accept':
            return (
                <Mini>
                    <p className="text-ink-3">
                        {change?.other} proposed a Change to {change?.section}
                    </p>
                    <p className="mt-1">
                        <WordDiff
                            words={[
                                { change: 'removed', text: change?.from ?? '' },
                                { change: 'added', text: change?.to ?? '' },
                            ]}
                        />
                    </p>
                    <p className={`mt-1 font-medium ${screen === 'accept' ? 'text-success-ink' : 'text-ink-3'}`}>
                        {screen === 'accept' ? 'Accepted by Alex Rivera' : 'Waiting for you: accept or decline'}
                    </p>
                </Mini>
            );
        case 'sign':
            return (
                <Mini>
                    <div className="grid grid-cols-2 gap-3">
                        {['Alex Rivera', 'Jordan Lee'].map((name) => (
                            <p
                                key={name}
                                className="border-b border-ink-3 font-serif text-lg text-signature-ink italic"
                            >
                                {name}
                            </p>
                        ))}
                    </div>
                    <p className="mt-1 text-ink-3">Each signer signs from their own link.</p>
                </Mini>
            );
        case 'verify':
            return (
                <Mini>
                    <p className="font-semibold text-success-ink">Verified: matches the signed copy</p>
                    <p className="mt-1 font-mono text-ink-3">Fingerprint cba5f674…</p>
                    <p className="mt-1 text-ink-3">Each side keeps the same PDF, fingerprint on every page.</p>
                </Mini>
            );
    }
}

/** (ai) Minutes since the page loaded, refreshed every 15 seconds; null until the browser has a clock. */
export function useMinutesHere() {
    const [arrived, setArrived] = useState<number | null>(null);
    const [now, setNow] = useState<number | null>(null);
    useEffect(() => {
        const start = Date.now();
        setArrived(start);
        setNow(start);
        const timer = window.setInterval(() => setNow(Date.now()), 15000);
        return () => window.clearInterval(timer);
    }, []);
    return arrived === null || now === null ? null : { minutes: Math.floor((now - arrived) / 60000), now };
}

export function Payoff({ scenario, href }: { scenario: Scenario; href: string }) {
    const here = useMinutesHere();
    if (here === null) return null;
    const total = handsOn(scenario);
    const ago =
        here.minutes === 0 ? 'less than a minute ago' : `${here.minutes} minute${here.minutes === 1 ? '' : 's'} ago`;
    const by = new Date(here.now + total * 60000).toLocaleTimeString([], { hour: 'numeric', minute: '2-digit' });
    const article = /^[aeiou]/i.test(scenario.noun) ? 'an' : 'a';

    return (
        <div className="mx-auto mt-16 grid max-w-3xl items-center gap-6 rounded-lg border border-line bg-surface p-6 text-left shadow-pop sm:grid-cols-[auto_1fr] sm:p-8">
            <div className="grid size-28 place-items-center rounded-full border-2 border-action text-center text-3xl font-semibold text-action tabular-nums">
                <span>
                    {total}
                    <span className="block text-xs font-medium text-ink-3">minutes</span>
                </span>
            </div>
            <div>
                <p className="text-xl font-semibold tracking-tight">You arrived {ago}.</p>
                <p className="mt-1 text-ink-2">
                    {here.minutes >= total
                        ? `That's longer than ${article} ${scenario.noun} takes here: about ${total} minutes of your time, and it would already be with ${scenario.other}.`
                        : `${article === 'an' ? 'An' : 'A'} ${scenario.noun} takes about ${total} minutes of your time. Start now and it could be with ${scenario.other} by ${by}.`}
                </p>
                <div className="mt-4">
                    <LinkButton href={href}>
                        {scenario.slug ? `Start ${article} ${scenario.noun}` : 'Bring your own contract'}
                    </LinkButton>
                </div>
            </div>
        </div>
    );
}
