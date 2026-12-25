import { Link, router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import {
    Button,
    Callout,
    Card,
    ClauseText,
    HashFingerprint,
    Modal,
    Page,
    Radio,
    TextArea,
    TextButton,
    TextField,
} from '../../../ui';
import type { Fingerprint, Section } from '../../../ui';
import { Decisions, type Decision } from '../../../counterparty/Decisions';
import { NetChanges, VersionNotes, type NetChange, type VersionNote } from '../../../versions/NetChanges';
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

/** (ai) A proposal still being written, in the form under its section. */
interface Open {
    section_id: string;
    effect: Effect | null;
    text: string;
    reason: string;
}

interface Draft {
    proposals: Omit<Proposal, 'key'>[];
    note: string;
    open: Open | null;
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
        changes_since: { since: string; changes: NetChange[]; notes: VersionNote[] } | null;
        standard_check: StandardCheck | null;
        /** (ai) Who will sign for the reviewer's side: as they named it before, or the reviewer themselves. */
        signatory: { name: string; email: string; title: string | null };
        /** (ai) The version is signed by all parties: nothing left to review. */
        signed: boolean;
        /** (ai) Their unsent work, saved on the server as they go (not an answer; the sender sees none of it). */
        draft: Draft | null;
        draft_saved_at: string | null;
        /** (ai) A newer published version they can move to; "ready to sign" waits until they do. */
        newer_version: string | null;
        /** (ai) The sender's own advisor: proposals and a note only, never "ready to sign" or who signs. */
        advisor: boolean;
        /** (ai) When they said they won't proceed, and why: the page then shows only that. */
        declined_at: string | null;
        declined_reason: string | null;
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
    if (review.declined_at) return <Declined review={review} />;
    return <Reviewing review={review} />;
}

/** (ai) After the sender withdraws the request: only that, not the text. */
function Withdrawn({ review }: Props) {
    return (
        <Page
            eyebrow={`${review.sent_by} ${review.advisor ? 'asked for your advice' : 'asked you to review'} · version ${review.version}`}
            title={review.title}
        >
            <Card title="This request was withdrawn">
                <p className="text-sm text-ink-2">
                    {review.sent_by} withdrew the request for review on {when(review.withdrawn_at!)}, so there&apos;s
                    nothing more you need to do. If you think this is a mistake, contact {review.sent_by} directly.
                </p>
            </Card>
        </Page>
    );
}

/** (ai) After they said they won't proceed: that, with their reason, and nothing left to answer. */
function Declined({ review }: Props) {
    return (
        <Page eyebrow={`${review.sent_by} asked you to review · version ${review.version}`} title={review.title}>
            <Card title="You won't proceed with this agreement">
                <p className="text-sm text-ink-2">
                    You told {review.sent_by} on {when(review.declined_at!)} that you won&apos;t proceed, so this review
                    is closed.
                </p>
                {review.declined_reason && (
                    <p className="mt-2 border-l-2 border-line pl-3 text-sm whitespace-pre-wrap">
                        <span className="text-ink-3">Your reason: </span>
                        {review.declined_reason}
                    </p>
                )}
                <p className="mt-2 text-sm text-ink-2">
                    If {review.sent_by} sends a new version, you&apos;ll get a new request.
                </p>
            </Card>
        </Page>
    );
}

function Reviewing({ review }: Props) {
    const { action, title, version, sent_by, message, standard, sections, fingerprint, responded, decisions } = review;
    // (ai) Unsent work is saved on the server as they go, so it survives another device, a private window, a cleared
    // cache or a colleague opening the same link. A draft is not an answer and not a version: nothing reaches the
    // sender until it is sent.
    const saved = review.draft;
    const [proposals, setProposals] = useState<Proposal[]>(
        (saved?.proposals ?? []).map((proposal, index) => ({ ...proposal, key: index + 1 })),
    );
    const [open, setOpen] = useState<Open | null>(saved?.open ?? null);
    const drafting = open?.section_id ?? null;
    const [announcement, setAnnouncement] = useState('');
    // (ai) Closing a proposal form puts focus back on that section's "Propose a change" and says what happened.
    const closeDraft = (sectionId: string, said = '') => {
        setOpen(null);
        setAnnouncement(said);
        window.requestAnimationFrame(() => document.getElementById(`propose-${sectionId}`)?.focus());
    };
    const [note, setNote] = useState(saved?.note ?? '');
    const [confirmReady, setConfirmReady] = useState(0);
    // (ai) Walking away is an answer too (lawyer round 4, item 2): it asks first, with an optional reason.
    const [declining, setDeclining] = useState(false);
    const [declineReason, setDeclineReason] = useState('');
    const [declineError, setDeclineError] = useState<string | null>(null);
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

    const snapshot = JSON.stringify({
        proposals: proposals.map(({ section_id, effect, text, reason }) => ({ section_id, effect, text, reason })),
        note,
        open,
    } satisfies Draft);
    const autosave = useAutosave(`${action}/draft`, snapshot, !review.signed);
    const newer = review.newer_version;
    const [moving, setMoving] = useState(false);
    const moveToNewest = () => {
        setMoving(true);
        router.post(`${action}/newest`, {}, { onFinish: () => setMoving(false) });
    };
    const send = (ready: boolean) => {
        autosave.hold();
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
                    // (ai) Sent: the server dropped the draft, so the empty page counts as saved.
                    setProposals([]);
                    setNote('');
                    setOpen(null);
                    autosave.settled(JSON.stringify({ proposals: [], note: '', open: null } satisfies Draft));
                },
                onError: (errors) =>
                    setError(
                        errors.proposals ?? errors.signatory_email ?? Object.values(errors)[0] ?? 'Please try again.',
                    ),
                onFinish: () => {
                    setSending(false);
                    autosave.release();
                },
            },
        );
    };

    return (
        <Page
            eyebrow={`${sent_by} ${review.advisor ? 'asks for your advice' : 'asks you to review'} · version ${version}`}
            title={title}
        >
            <p role="status" className="sr-only">
                {announcement}
            </p>
            {message && (
                <p className="mb-4 max-w-2xl border-l-2 border-line pl-3 text-sm text-ink-2">
                    <span className="font-medium">{sent_by}:</span> {message}
                </p>
            )}
            {newer && !review.signed && (
                <Callout
                    tone="warning"
                    title={`Version ${newer} was published after this one`}
                    className="mb-4 max-w-2xl"
                >
                    <p>
                        You are reading version {version}. Review version {newer} to see what changed and to answer on
                        the current text.
                    </p>
                    <Button type="button" disabled={moving} onClick={moveToNewest}>
                        Review version {newer}
                    </Button>
                </Callout>
            )}
            {responded && (
                <p className="mb-4 rounded-md bg-success-soft px-4 py-3 text-sm text-success-ink ring-1 ring-success-line">
                    You answered on {when(responded.responded_at)}:{' '}
                    {responded.proposals > 0
                        ? `${responded.proposals} proposed change${responded.proposals === 1 ? '' : 's'}`
                        : review.advisor
                          ? 'a note'
                          : newer
                            ? `ready to sign version ${version} (${newer} is current)`
                            : 'ready to sign'}
                    . {sent_by} has been told. You can propose more below if you need to.
                </p>
            )}
            {review.changes_since && (
                <div className="mb-6">
                    <Card title={`What changed since you reviewed version ${review.changes_since.since}`}>
                        <VersionNotes notes={review.changes_since.notes} />
                        <NetChanges changes={review.changes_since.changes} />
                    </Card>
                </div>
            )}
            {(decisions.length > 0 || review.notes.length > 0) && (
                <div className="mb-6">
                    <Card title={`What ${sent_by} decided about your proposals`}>
                        <Decisions decisions={decisions} mine />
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
                    {/* (ai) Past every "Propose a change" in one step: on a long agreement that's 170 Tabs (A11Y-41). */}
                    {' · '}
                    <a
                        href="#your-answer"
                        onClick={(event) => {
                            event.preventDefault();
                            const answer = document.getElementById('your-answer');
                            answer?.scrollIntoView({ block: 'start' });
                            answer?.focus({ preventScroll: true });
                        }}
                        className="underline"
                    >
                        Go to your answer
                    </a>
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
                            (drafting === section.id && open ? (
                                <ProposalForm
                                    section={section}
                                    takesChange={takesChange(section)}
                                    value={open}
                                    onChange={setOpen}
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
                                    onClick={() =>
                                        setOpen({
                                            section_id: section.id,
                                            effect: takesChange(section) ? 'replaces' : null,
                                            // (ai) "Replace" starts from the section's own words, so a small change
                                            // stays small (lawyer round 4, item 5).
                                            text: section.text,
                                            reason: '',
                                        })
                                    }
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
                        <p className="mb-2 text-xs text-ink-3">Not sent yet.</p>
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
                    <div id="your-answer" tabIndex={-1} className="scroll-mt-4 rounded-lg outline-none">
                        <Card title="Your answer">
                            <div className="space-y-3">
                                {/* (ai) Only an answer that it's ready to sign names a signer: whoever proposes
                                changes (often counsel) is not assumed to sign. */}
                                {proposals.length === 0 && !newer && !review.advisor && (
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
                                )}
                                <TextArea
                                    label={`A note for ${sent_by} (optional)`}
                                    name="response"
                                    rows={3}
                                    value={note}
                                    onChange={(event) => setNote(event.target.value)}
                                />
                                {error && <p className="text-sm text-danger-ink">{error}</p>}
                                <div className="flex flex-wrap items-center justify-end gap-x-4 gap-y-2">
                                    <DraftStatus
                                        state={autosave.state}
                                        savedAt={review.draft_saved_at}
                                        retry={autosave.retry}
                                    />
                                    {proposals.length > 0 ? (
                                        <Button type="button" disabled={sending} onClick={() => send(false)}>
                                            Send {proposals.length} proposal{proposals.length === 1 ? '' : 's'}
                                        </Button>
                                    ) : review.advisor ? (
                                        // (ai) Whether it's ready to sign is the other side's call; an advisor sends a note.
                                        <Button
                                            type="button"
                                            disabled={sending || note.trim() === ''}
                                            onClick={() => send(false)}
                                        >
                                            Send note
                                        </Button>
                                    ) : newer ? (
                                        // (ai) "Ready" here would approve text that is no longer current.
                                        <Button type="button" disabled={moving} onClick={moveToNewest}>
                                            Review version {newer}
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
                                                if (undecided > 0) setConfirmReady(undecided);
                                                else send(true);
                                            }}
                                        >
                                            It&apos;s ready to sign
                                            {decisions.some((decision) => decision.outcome === 'open') && '…'}
                                        </Button>
                                    )}
                                </div>
                                {!review.advisor && (
                                    <p className="border-t border-line-soft pt-3 text-sm text-ink-3">
                                        Not going ahead?{' '}
                                        <TextButton onClick={() => setDeclining(true)} className="text-ink-2">
                                            We won&apos;t proceed…
                                        </TextButton>
                                    </p>
                                )}
                            </div>
                        </Card>
                    </div>
                )}
            </div>

            <Modal
                open={declining}
                onClose={() => setDeclining(false)}
                title="Tell them you won't proceed?"
                description={`${sent_by} hears at once, and this review closes. Any proposals you haven’t sent are dropped.`}
            >
                <div className="space-y-3">
                    <TextArea
                        label={`Reason for ${sent_by} (optional)`}
                        name="reason"
                        rows={3}
                        value={declineReason}
                        error={declineError ?? undefined}
                        onChange={(event) => setDeclineReason(event.target.value)}
                    />
                    <div className="flex justify-end gap-2">
                        <Button variant="secondary" onClick={() => setDeclining(false)} data-autofocus>
                            Keep reviewing
                        </Button>
                        <Button
                            variant="danger"
                            disabled={sending}
                            data-describe
                            onClick={() => {
                                setSending(true);
                                router.post(
                                    `${action}/declines`,
                                    { reason: declineReason },
                                    {
                                        preserveScroll: true,
                                        onSuccess: () => setDeclining(false),
                                        onError: (errors) => setDeclineError(errors.reason ?? null),
                                        onFinish: () => setSending(false),
                                    },
                                );
                            }}
                        >
                            We won&apos;t proceed
                        </Button>
                    </div>
                </div>
            </Modal>

            <Modal open={confirmReady > 0} onClose={() => setConfirmReady(0)} title="Ready to sign as it stands?">
                <p className="text-sm text-ink-2">
                    {confirmReady} of your proposals {confirmReady === 1 ? 'is' : 'are'} still undecided. Saying
                    it&apos;s ready to sign accepts version {version} without them.
                </p>
                <div className="mt-6 flex justify-end gap-2">
                    <Button variant="secondary" onClick={() => setConfirmReady(0)}>
                        Keep reviewing
                    </Button>
                    <Button
                        onClick={() => {
                            setConfirmReady(0);
                            send(true);
                        }}
                    >
                        It&apos;s ready to sign
                    </Button>
                </div>
            </Modal>
            <LeaveGuard unsaved={autosave.state === 'failed'} retry={autosave.retry} />
        </Page>
    );
}

function ProposalForm({
    section,
    takesChange,
    value,
    onChange,
    onCancel,
    onAdd,
}: {
    section: Section;
    takesChange: boolean;
    /** (ai) Held by the page, so the proposal being written is part of the saved draft. */
    value: Open;
    onChange: (value: Open) => void;
    onCancel: () => void;
    onAdd: (proposal: Omit<Proposal, 'key' | 'section_id'>) => void;
}) {
    const effect = value.effect ?? 'replaces';
    const { text, reason } = value;
    // (ai) Replace starts from the section's words; Add to and Remove start empty, unless something was typed.
    const setEffect = (next: Effect) =>
        onChange({
            ...value,
            effect: next,
            text:
                next === 'replaces' && text.trim() === ''
                    ? section.text
                    : next !== 'replaces' && text === section.text
                      ? ''
                      : text,
        });
    const setText = (next: string) => onChange({ ...value, text: next });
    const setReason = (next: string) => onChange({ ...value, reason: next });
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

/**
 * (ai) Saves the page's draft a moment after each pause, in the background (no progress bar, no cancelled clicks),
 * and once more if the tab is closed with something unsaved. `hold` and `release` pause it around sending the answer.
 */
function useAutosave(url: string, snapshot: string, enabled: boolean) {
    const [state, setState] = useState<'saved' | 'pending' | 'saving' | 'failed'>('saved');
    const lastSaved = useRef(snapshot);
    const current = useRef(snapshot);
    const inFlight = useRef(false);
    const held = useRef(false);
    const timer = useRef<number | undefined>(undefined);
    current.current = snapshot;

    const flush = useRef(() => {});
    flush.current = () => {
        window.clearTimeout(timer.current);
        if (!enabled || held.current || inFlight.current || current.current === lastSaved.current) return;
        const sent = current.current;
        let ok = false;
        inFlight.current = true;
        setState('saving');
        router.put(
            url,
            { draft: sent },
            {
                async: true,
                showProgress: false,
                preserveScroll: true,
                preserveState: true,
                // (ai) The page answers the save, but the address stays the review's own, so a reload works.
                preserveUrl: true,
                // (ai) A failed save is shown on the page ("not saved · Try again"), not raised as an error.
                onNetworkError: () => false,
                onHttpException: () => false,
                onSuccess: () => {
                    ok = true;
                    lastSaved.current = sent;
                },
                onFinish: () => {
                    inFlight.current = false;
                    if (!ok) return setState('failed');
                    if (current.current === lastSaved.current) return setState('saved');
                    setState('pending');
                    flush.current();
                },
            },
        );
    };

    useEffect(() => {
        if (!enabled || snapshot === lastSaved.current) return;
        setState((was) => (was === 'saving' ? was : 'pending'));
        timer.current = window.setTimeout(() => flush.current(), 1000);
        return () => window.clearTimeout(timer.current);
    }, [snapshot, enabled]);

    // (ai) Closing or reloading the tab: browsers allow only their own "Leave site?" box, so save at once instead.
    useEffect(() => {
        const leaving = () => {
            if (!enabled || held.current || current.current === lastSaved.current) return;
            const token = document.cookie.match(/(?:^|; )XSRF-TOKEN=([^;]*)/)?.[1];
            void fetch(url, {
                method: 'PUT',
                keepalive: true,
                credentials: 'same-origin',
                headers: {
                    'Content-Type': 'application/json',
                    Accept: 'application/json',
                    ...(token ? { 'X-XSRF-TOKEN': decodeURIComponent(token) } : {}),
                },
                body: JSON.stringify({ draft: current.current }),
            });
        };
        window.addEventListener('pagehide', leaving);
        return () => window.removeEventListener('pagehide', leaving);
    }, [url, enabled]);

    return {
        state,
        retry: () => flush.current(),
        hold: () => {
            held.current = true;
            window.clearTimeout(timer.current);
        },
        release: () => {
            held.current = false;
        },
        settled: (empty: string) => {
            lastSaved.current = empty;
            setState('saved');
        },
    };
}

/** (ai) A quiet line beside Send: when the draft was last saved, or that the latest isn't saved yet. */
function DraftStatus({
    state,
    savedAt,
    retry,
}: {
    state: 'saved' | 'pending' | 'saving' | 'failed';
    savedAt: string | null;
    retry: () => void;
}) {
    return (
        <p aria-live="polite" className={`mr-auto text-xs ${state === 'failed' ? 'text-danger-ink' : 'text-ink-3'}`}>
            {state === 'failed' ? (
                <>
                    Your latest changes are not saved.{' '}
                    <TextButton onClick={retry} className="text-xs">
                        Try again
                    </TextButton>
                </>
            ) : state === 'saved' ? (
                savedAt && `Draft saved ${new Date(savedAt).toLocaleTimeString([], { timeStyle: 'short' })}`
            ) : (
                'Saving draft…'
            )}
        </p>
    );
}

/**
 * (ai) Leaving within the app while the latest changes failed to save: the app's own dialog, not the browser's. With
 * saving as they go, this is the only time leaving needs a word.
 */
function LeaveGuard({ unsaved, retry }: { unsaved: boolean; retry: () => void }) {
    const [leaving, setLeaving] = useState<string | null>(null);
    useEffect(() => {
        if (!unsaved) return;
        return router.on('before', (event) => {
            const visit = event.detail.visit;
            if (visit.method !== 'get') return true;
            setLeaving(visit.url.href);
            return false;
        });
    }, [unsaved]);

    return (
        <Modal open={leaving !== null} onClose={() => setLeaving(null)} title="Your latest changes aren't saved">
            <p className="text-sm text-ink-2">
                The last save didn&apos;t go through, so leaving now loses your most recent edits. Stay to try again.
            </p>
            <div className="mt-6 flex justify-end gap-2">
                <Button
                    variant="secondary"
                    onClick={() => {
                        const href = leaving;
                        setLeaving(null);
                        if (href) window.location.assign(href);
                    }}
                >
                    Leave anyway
                </Button>
                <Button
                    onClick={() => {
                        setLeaving(null);
                        retry();
                    }}
                >
                    Stay and save
                </Button>
            </div>
        </Modal>
    );
}
