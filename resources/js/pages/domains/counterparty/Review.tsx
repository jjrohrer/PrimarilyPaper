import { Link, router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { Button, Card, ClauseText, HashFingerprint, Page, Radio, TextArea, TextButton, TextField } from '../../../ui';
import type { Fingerprint, Section } from '../../../ui';
import { Decisions, type Decision } from '../../../counterparty/Decisions';
import { NetChanges, type NetChange } from '../../../versions/NetChanges';
import { StandardBadge, type StandardCheck } from '../../../verification/StandardBadge';
import { when } from '../../../signing/SignerList';

type Effect = 'replaces' | 'adds_to' | 'removes';

interface Proposal {
    key: number;
    section_id: string;
    /** (ai) Only on standard terms: what the Change does to the section. */
    effect: Effect | null;
    text: string;
    reason: string;
}

interface Props {
    review: {
        action: string;
        title: string;
        version: string;
        sent_by: string;
        message: string | null;
        standard: string | null;
        sections: Section[];
        fingerprint: Fingerprint;
        responded: { responded_at: string; ready_to_sign: boolean; proposals: number; response: string | null } | null;
        decisions: Decision[];
        withdrawn_at: string | null;
        notes: { author: string; body: string; created_at: string }[];
        changes_since: { since: string; changes: NetChange[] } | null;
        standard_check: StandardCheck | null;
        /** (ai) Who will sign for the reviewer's side: as they named it before, or the reviewer themselves. */
        signatory: { name: string; email: string; title: string | null };
        /** (ai) The version is signed by all parties: nothing left to review. */
        signed: boolean;
    };
}

const effects: { value: Effect; label: string; field: string }[] = [
    { value: 'replaces', label: 'Replace it', field: 'What it should say instead' },
    { value: 'adds_to', label: 'Add to it', field: 'What to add' },
    { value: 'removes', label: 'Remove it', field: '' },
];

/**
 * (ai) What the other side sees behind their review link: the exact published version with its fingerprint, a way to
 * propose a change beside each section (on standard terms, a Change that replaces, adds to or removes it), and one
 * answer at the end: send the proposals, or say it's ready to sign.
 */
export default function Review({ review }: Props) {
    if (review.withdrawn_at) return <Withdrawn review={review} />;
    return <Reviewing review={review} />;
}

/** (ai) After the sender withdraws the request: only that, not the text. */
function Withdrawn({ review }: Props) {
    return (
        <Page eyebrow={`${review.sent_by} asked you to review · version ${review.version}`} title={review.title}>
            <Card title="This request was withdrawn">
                <p className="text-sm text-ink-2">
                    {review.sent_by} withdrew the request for review on {when(review.withdrawn_at!)}, so there&apos;s
                    nothing more you need to do. If you think this is a mistake, contact {review.sent_by} directly.
                </p>
            </Card>
        </Page>
    );
}

function Reviewing({ review }: Props) {
    const { action, title, version, sent_by, message, standard, sections, fingerprint, responded, decisions } = review;
    // (ai) Unsent proposals are kept on this device, so a reload or a wrong click doesn't lose them (a reviewer lost
    // three). Keyed by the version's fingerprint: a new link to the same version finds them again.
    const draftKey = `review-draft:${fingerprint.hash}`;
    const saved = readDraft(draftKey);
    const [proposals, setProposals] = useState<Proposal[]>(saved?.proposals ?? []);
    const [drafting, setDrafting] = useState<string | null>(null);
    const [announcement, setAnnouncement] = useState('');
    // (ai) Closing a proposal form puts focus back on that section's "Propose a change" and says what happened.
    const closeDraft = (sectionId: string, said = '') => {
        setDrafting(null);
        setAnnouncement(said);
        window.requestAnimationFrame(() => document.getElementById(`propose-${sectionId}`)?.focus());
    };
    const [note, setNote] = useState(saved?.note ?? '');
    const [error, setError] = useState<string | null>(null);
    const [sending, setSending] = useState(false);
    const [signer, setSigner] = useState({
        name: review.signatory.name,
        email: review.signatory.email,
        title: review.signatory.title ?? '',
    });
    const byId = new Map(sections.map((section) => [section.id, section]));
    const takesChange = (section: Section) =>
        standard !== null && (section.kind === 'clause' || section.kind === 'paragraph');

    const unsent = proposals.length > 0 || note.trim() !== '';
    useEffect(() => {
        writeDraft(draftKey, unsent ? { proposals, note } : null);
    }, [draftKey, proposals, note, unsent]);
    useEffect(() => {
        if (!unsent) return;
        const warn = (event: BeforeUnloadEvent) => event.preventDefault();
        window.addEventListener('beforeunload', warn);
        // (ai) Leaving through a link in the app: ask, unless it's this page's own answer being sent.
        const off = router.on(
            'before',
            (event) =>
                event.detail.visit.method !== 'get' ||
                window.confirm('Your proposals have not been sent. They are saved on this device. Leave this page?'),
        );
        return () => {
            window.removeEventListener('beforeunload', warn);
            off();
        };
    }, [unsent]);

    const send = (ready: boolean) => {
        setSending(true);
        setError(null);
        router.post(
            action,
            {
                proposals: JSON.stringify(
                    proposals.map(({ section_id, effect, text, reason }) => ({ section_id, effect, text, reason })),
                ),
                response: note,
                ready,
                signatory_name: signer.name,
                signatory_email: signer.email,
                signatory_title: signer.title,
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    setProposals([]);
                    setNote('');
                    writeDraft(draftKey, null);
                },
                onError: (errors) =>
                    setError(
                        errors.proposals ?? errors.signatory_email ?? Object.values(errors)[0] ?? 'Please try again.',
                    ),
                onFinish: () => setSending(false),
            },
        );
    };

    return (
        <Page eyebrow={`${sent_by} asks you to review · version ${version}`} title={title}>
            <p role="status" className="sr-only">
                {announcement}
            </p>
            {message && (
                <p className="mb-4 max-w-2xl border-l-2 border-line pl-3 text-sm text-ink-2">
                    <span className="font-medium">{sent_by}:</span> {message}
                </p>
            )}
            {responded && (
                <p className="mb-4 rounded-md bg-success-soft px-4 py-3 text-sm text-success-ink ring-1 ring-success-line">
                    You answered on {when(responded.responded_at)}:{' '}
                    {responded.proposals > 0
                        ? `${responded.proposals} proposed change${responded.proposals === 1 ? '' : 's'}`
                        : 'ready to sign'}
                    . {sent_by} has been told. You can propose more below if you need to.
                </p>
            )}
            {review.changes_since && (
                <div className="mb-6">
                    <Card title={`What changed since you reviewed version ${review.changes_since.since}`}>
                        <NetChanges changes={review.changes_since.changes} />
                    </Card>
                </div>
            )}
            {(decisions.length > 0 || review.notes.length > 0) && (
                <div className="mb-6">
                    <Card title={`What ${sent_by} decided about your proposals`}>
                        <Decisions decisions={decisions} />
                        {review.notes.length > 0 && (
                            <ul className="mt-3 space-y-2 border-t border-line-soft pt-3 text-sm">
                                {review.notes.map((note, index) => (
                                    <li key={index} className="border-l-2 border-line pl-3">
                                        <span className="font-medium">{note.author}:</span> {note.body}{' '}
                                        <span className="text-ink-3">· {when(note.created_at)}</span>
                                    </li>
                                ))}
                            </ul>
                        )}
                        <p className="mt-3 text-sm text-ink-3">
                            To reply, propose again below or add a note with your answer.
                        </p>
                    </Card>
                </div>
            )}
            {review.signed ? (
                <p className="mb-6 max-w-2xl rounded-md bg-surface-muted px-4 py-3 text-sm text-ink-2 ring-1 ring-line-soft">
                    Version {version} is signed by all parties. This review is closed. No response is needed.{' '}
                    <Link href={`${action}/printout`} className="underline">
                        Printout and PDF
                    </Link>
                </p>
            ) : (
                <p className="mb-6 max-w-2xl text-sm text-ink-2">
                    Use <span className="font-medium">Propose a change</span> beside a section to propose new wording.
                    {standard && ` The ${standard} standard terms are amended through Changes, not edited.`}{' '}
                    <Link href={`${action}/printout`} className="underline">
                        Printout and PDF
                    </Link>
                </p>
            )}

            {review.standard_check && (
                <div className="mb-4">
                    <StandardBadge check={review.standard_check} />
                </div>
            )}
            <article className="space-y-3 rounded-lg border border-line-soft bg-surface p-6 leading-relaxed sm:p-8">
                {sections.map((section) => (
                    <div
                        key={section.id}
                        id={`section-${section.id}`}
                        className="group"
                        style={{ marginLeft: `${Math.max(0, section.depth - 1) * 1.5}rem` }}
                    >
                        <ClauseText section={section} />
                        {section.kind !== 'title' &&
                            !isCredit(section) &&
                            !review.signed &&
                            (drafting === section.id ? (
                                <ProposalForm
                                    section={section}
                                    takesChange={takesChange(section)}
                                    onCancel={() => closeDraft(section.id)}
                                    onAdd={(proposal) => {
                                        setProposals((current) => [
                                            ...current,
                                            { ...proposal, key: Date.now(), section_id: section.id },
                                        ]);
                                        closeDraft(
                                            section.id,
                                            `Proposal for ${place(section)} added to Your proposals.`,
                                        );
                                    }}
                                />
                            ) : (
                                <TextButton
                                    id={`propose-${section.id}`}
                                    onClick={() => setDrafting(section.id)}
                                    className="text-xs"
                                >
                                    Propose a change<span className="sr-only"> to {place(section)}</span>
                                </TextButton>
                            ))}
                    </div>
                ))}
            </article>
            <div className="mt-3">
                <HashFingerprint fingerprint={fingerprint} />
            </div>

            <div className="mt-8 space-y-6">
                {proposals.length > 0 && (
                    <Card title={`Your proposals (${proposals.length})`}>
                        <p className="mb-2 text-xs text-ink-3">Not sent yet. Saved on this device.</p>
                        <ul className="divide-y divide-line-soft text-sm">
                            {proposals.map((proposal) => {
                                const section = byId.get(proposal.section_id);
                                return (
                                    <li key={proposal.key} className="space-y-1 py-2">
                                        <div className="flex flex-wrap items-baseline justify-between gap-2">
                                            <span className="font-medium">
                                                {place(section)}
                                                {proposal.effect &&
                                                    ` · ${effects.find((each) => each.value === proposal.effect)?.label.toLowerCase()}`}
                                            </span>
                                            <TextButton
                                                onClick={() =>
                                                    setProposals((current) =>
                                                        current.filter((each) => each !== proposal),
                                                    )
                                                }
                                                className="text-xs text-ink-3"
                                            >
                                                Remove
                                            </TextButton>
                                        </div>
                                        {proposal.text && <p className="whitespace-pre-wrap">{proposal.text}</p>}
                                        {proposal.reason && <p className="text-ink-2">Why: {proposal.reason}</p>}
                                    </li>
                                );
                            })}
                        </ul>
                    </Card>
                )}

                {review.signed ? (
                    <Card title={`Version ${version} is signed by all parties`}>
                        <p className="text-sm text-ink-2">This review is closed. No response is needed.</p>
                    </Card>
                ) : (
                    <Card title="Your answer">
                        <div className="space-y-3">
                            <fieldset className="grid gap-3 sm:grid-cols-3">
                                <legend className="mb-2 text-sm font-medium text-ink-2">
                                    Who will sign for your side
                                </legend>
                                <TextField
                                    label="Name"
                                    name="signatory_name"
                                    value={signer.name}
                                    onChange={(event) => setSigner({ ...signer, name: event.target.value })}
                                />
                                <TextField
                                    label="Email"
                                    name="signatory_email"
                                    type="email"
                                    value={signer.email}
                                    onChange={(event) => setSigner({ ...signer, email: event.target.value })}
                                />
                                <TextField
                                    label="Title (optional)"
                                    name="signatory_title"
                                    value={signer.title}
                                    onChange={(event) => setSigner({ ...signer, title: event.target.value })}
                                />
                            </fieldset>
                            <TextArea
                                label={`A note for ${sent_by} (optional)`}
                                name="response"
                                rows={3}
                                value={note}
                                onChange={(event) => setNote(event.target.value)}
                            />
                            {error && <p className="text-sm text-danger-ink">{error}</p>}
                            <div className="flex flex-wrap justify-end gap-2">
                                {proposals.length > 0 ? (
                                    <Button type="button" disabled={sending} onClick={() => send(false)}>
                                        Send {proposals.length} proposal{proposals.length === 1 ? '' : 's'}
                                    </Button>
                                ) : (
                                    <Button
                                        type="button"
                                        disabled={sending}
                                        onClick={() => {
                                            // (ai) With their earlier proposals still undecided, "ready" is easy to click by
                                            // mistake (a lawyer nearly did): ask first.
                                            const undecided = decisions.filter(
                                                (decision) => decision.outcome === 'open',
                                            ).length;
                                            if (
                                                undecided > 0 &&
                                                !window.confirm(
                                                    `${undecided} of your proposals ${undecided === 1 ? 'is' : 'are'} still undecided. Confirm it is ready to sign as it stands?`,
                                                )
                                            )
                                                return;
                                            send(true);
                                        }}
                                    >
                                        It&apos;s ready to sign
                                    </Button>
                                )}
                            </div>
                        </div>
                    </Card>
                )}
            </div>
        </Page>
    );
}

function ProposalForm({
    section,
    takesChange,
    onCancel,
    onAdd,
}: {
    section: Section;
    takesChange: boolean;
    onCancel: () => void;
    onAdd: (proposal: Omit<Proposal, 'key' | 'section_id'>) => void;
}) {
    const [effect, setEffect] = useState<Effect>('replaces');
    const [text, setText] = useState(takesChange ? '' : section.text);
    const [reason, setReason] = useState('');
    const removing = takesChange && effect === 'removes';
    const label = takesChange
        ? (effects.find((each) => each.value === effect)?.field ?? '')
        : section.kind === 'field'
          ? `New value for ${section.heading}`
          : 'New wording';

    // (ai) Opening the form puts focus in it, so keyboard users don't lose their place (A11Y-2).
    const box = useRef<HTMLDivElement>(null);
    useEffect(() => {
        box.current?.querySelector<HTMLElement>('textarea, input')?.focus();
    }, []);

    return (
        <div ref={box} className="mt-2 space-y-3 rounded-md border border-line-soft bg-surface-muted p-3 text-sm">
            {takesChange && (
                <fieldset className="flex flex-wrap gap-4">
                    <legend className="sr-only">What the change does</legend>
                    {effects.map((each) => (
                        <Radio
                            key={each.value}
                            name={`effect-${section.id}`}
                            checked={effect === each.value}
                            onChange={() => setEffect(each.value)}
                            label={each.label}
                        />
                    ))}
                </fieldset>
            )}
            {!removing && (
                <TextArea
                    label={label}
                    name="text"
                    rows={4}
                    value={text}
                    onChange={(event) => setText(event.target.value)}
                />
            )}
            <TextArea
                label="Why (optional)"
                name="reason"
                rows={2}
                value={reason}
                onChange={(event) => setReason(event.target.value)}
            />
            <div className="flex justify-end gap-2">
                <Button type="button" variant="secondary" onClick={onCancel}>
                    Cancel
                </Button>
                <Button
                    type="button"
                    disabled={!removing && text.trim() === ''}
                    onClick={() => onAdd({ effect: takesChange ? effect : null, text: removing ? '' : text, reason })}
                >
                    Add proposal
                </Button>
            </div>
        </div>
    );
}

function place(section: Section | undefined) {
    if (!section) return 'A section';
    if (section.kind === 'field') return `Cover Page: ${section.heading}`;
    return section.reference ?? section.label ?? section.heading ?? 'A section';
}

/** (ai) The publisher's licence credit (CC BY) isn't open to negotiation, so it gets no "Propose a change". */
function isCredit(section: Section): boolean {
    return /^Based on the .* used under the Creative Commons/i.test(section.text);
}

interface Draft {
    proposals: Proposal[];
    note: string;
}

/** (ai) This device's unsent proposals for a version, if any. Storage can be blocked; then there's simply no draft. */
function readDraft(key: string): Draft | null {
    try {
        const raw = window.localStorage.getItem(key);
        return raw ? (JSON.parse(raw) as Draft) : null;
    } catch {
        return null;
    }
}

function writeDraft(key: string, draft: Draft | null) {
    try {
        if (draft) window.localStorage.setItem(key, JSON.stringify(draft));
        else window.localStorage.removeItem(key);
    } catch {
        // (ai) Private mode or blocked storage: the leave-page warning still protects the work.
    }
}
