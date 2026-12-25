import { useState } from 'react';

import {
    Badge,
    Button,
    Callout,
    Card,
    DetailList,
    MenuItem,
    MoreMenu,
    Page,
    SegmentedControl,
    Table,
    TextArea,
    TextButton,
    WordDiff,
    type WordChange,
} from '../../../ui';

type Stage = 'draft' | 'review' | 'sign' | 'signed';

interface Clause {
    id: string;
    number: string;
    heading?: string;
    text: string;
    depth: number;
    /** (ai) What it said in the previous agreement, word by word, when it changed. */
    changed?: WordChange[];
    comment?: { by: string; text: string };
}

const STAGES: { value: Stage; label: string }[] = [
    { value: 'draft', label: 'Draft' },
    { value: 'review', label: 'Review' },
    { value: 'sign', label: 'Signature' },
    { value: 'signed', label: 'In effect' },
];

const same = (text: string): WordChange => ({ change: 'same', text });
const swap = (from: string, to: string): WordChange[] => [
    { change: 'removed', text: from },
    { change: 'added', text: to },
];

const CLAUSES: Clause[] = [
    { id: 'c1', number: '1.', heading: 'Services', text: '', depth: 0 },
    {
        id: 'c11',
        number: '1.1',
        text: 'Consultant will provide the data engineering services described in each statement of work signed by both parties.',
        depth: 1,
    },
    { id: 'c2', number: '2.', heading: 'Fees and Payment', text: '', depth: 0 },
    {
        id: 'c21',
        number: '2.1',
        text: 'Client will pay Consultant $240 per hour.',
        depth: 1,
        changed: [same('Client will pay Consultant'), ...swap('$225', '$240'), same('per hour.')],
    },
    {
        id: 'c22',
        number: '2.2',
        text: 'Client will pay each undisputed invoice within 45 days of receipt.',
        depth: 1,
        changed: [
            same('Client will pay each undisputed invoice within'),
            ...swap('30', '45'),
            same('days of receipt.'),
        ],
        comment: { by: 'Dana at NurseHub', text: 'Can we keep this at 30 days?' },
    },
    { id: 'c3', number: '3.', heading: 'Term', text: '', depth: 0 },
    {
        id: 'c31',
        number: '3.1',
        text: 'This Agreement starts on January 1, 2027 and continues for 24 months.',
        depth: 1,
        changed: [
            same('This Agreement starts on January 1, 2027 and continues for'),
            ...swap('12', '24'),
            same('months.'),
        ],
    },
    {
        id: 'c32',
        number: '3.2',
        text: 'Either party may terminate for material breach not cured within 30 days after written notice.',
        depth: 1,
    },
];

const HEADLINES = [
    { label: 'Parties', value: 'Harbor Line Consulting LLC and NurseHub, Inc.' },
    { label: 'Fees', value: '$240 per hour, paid within 45 days', from: 'c21', was: '$225, 30 days' },
    { label: 'Term', value: 'January 1, 2027 for 24 months', from: 'c31', was: '12 months' },
    { label: 'Ending it', value: '30 days to cure a material breach', from: 'c32' },
];

/** (ai) What to do next at each stage: one thing, said once. */
const NEXT: Record<Stage, { title: string; text: string; action: string; tone: 'info' | 'warning' | 'success' }> = {
    draft: {
        title: 'Next: send it to NurseHub for review',
        text: 'Three sections differ from the 2025 agreement. Publishing makes this version 1.0, which is what they will see.',
        action: 'Publish and send…',
        tone: 'info',
    },
    review: {
        title: 'Next: answer Dana’s comment on 2.2',
        text: 'NurseHub has read version 1.0 and asked for one change.',
        action: 'Go to the comment',
        tone: 'warning',
    },
    sign: {
        title: 'Waiting for NurseHub to sign',
        text: 'You signed on December 22. Dana was sent the link the same day and has opened it.',
        action: 'Send a reminder',
        tone: 'info',
    },
    signed: {
        title: 'Signed and in effect until December 31, 2028',
        text: 'Both parties signed version 1.1 on December 23, 2026.',
        action: 'Download signed PDF',
        tone: 'success',
    },
};

const people: Record<Stage, { label: string; value: string }[]> = {
    draft: [
        { label: 'You', value: 'Drafting' },
        { label: 'Dana, NurseHub', value: 'Not sent yet' },
    ],
    review: [
        { label: 'You', value: '1 comment to answer' },
        { label: 'Dana, NurseHub', value: 'Asked for 1 change' },
        { label: 'Your advisor', value: 'No concerns' },
    ],
    sign: [
        { label: 'You', value: 'Signed December 22' },
        { label: 'Dana, NurseHub', value: 'Opened, not signed' },
    ],
    signed: [
        { label: 'You', value: 'Signed December 22' },
        { label: 'Dana, NurseHub', value: 'Signed December 23' },
    ],
};

/** (ai) An engagement, and the agreement page its rows open. Sample data; nothing is saved. */
export default function AgreementHomeMockup() {
    const [stage, setStage] = useState<Stage>('draft');
    const [open, setOpen] = useState(false);

    return open ? (
        <AgreementHome stage={stage} setStage={setStage} onBack={() => setOpen(false)} />
    ) : (
        <EngagementHome stage={stage} onOpen={() => setOpen(true)} />
    );
}

function EngagementHome({ stage, onOpen }: { stage: Stage; onOpen: () => void }) {
    return (
        <Page
            eyebrow="Mockup · Engagement"
            title="NurseHub"
            aside={
                <div className="flex gap-2">
                    <Button variant="secondary">Import a contract…</Button>
                    <Button>New agreement</Button>
                </div>
            }
        >
            <section className="mb-8">
                <h2 className="mb-3 text-lg font-semibold">Working on</h2>
                <Card>
                    <div className="flex flex-wrap items-start justify-between gap-4">
                        <div className="min-w-0">
                            <p className="text-lg font-semibold">
                                <TextButton onClick={onOpen}>Consulting Services Agreement 2027</TextButton>
                            </p>
                            <p className="mt-1 text-sm text-ink-2">{NEXT[stage].title}</p>
                            <p className="mt-1 text-sm text-ink-3">
                                $240 per hour · 24 months from January 1, 2027 · 3 sections changed from 2025
                            </p>
                        </div>
                        <Badge tone={stage === 'signed' ? 'success' : 'info'}>
                            {STAGES.find((each) => each.value === stage)!.label}
                        </Badge>
                    </div>
                </Card>
            </section>
            <section>
                <h2 className="mb-3 text-lg font-semibold">In effect and past</h2>
                <Table head={['Agreement', 'Status', 'Dates']}>
                    <tr>
                        <td className="px-3 py-2 font-medium">Consulting Services Agreement 2025</td>
                        <td className="px-3 py-2">Original, checked</td>
                        <td className="px-3 py-2">March 3, 2025 to March 2, 2026</td>
                    </tr>
                    <tr>
                        <td className="px-3 py-2 font-medium">Mutual NDA</td>
                        <td className="px-3 py-2">In effect</td>
                        <td className="px-3 py-2">Since February 10, 2025</td>
                    </tr>
                </Table>
            </section>
        </Page>
    );
}

function AgreementHome({
    stage,
    setStage,
    onBack,
}: {
    stage: Stage;
    setStage: (stage: Stage) => void;
    onBack: () => void;
}) {
    const [clauses, setClauses] = useState(CLAUSES);
    const [editing, setEditing] = useState<string | null>(null);
    const [showChanges, setShowChanges] = useState(false);
    const next = NEXT[stage];
    const locked = stage === 'sign' || stage === 'signed';
    const go = (id: string) => document.getElementById(id)?.scrollIntoView({ block: 'center', behavior: 'smooth' });

    return (
        <Page
            eyebrow="Mockup · NurseHub"
            title="Consulting Services Agreement 2027"
            aside={
                <div className="flex items-center gap-2">
                    <Button variant="secondary">Download PDF</Button>
                    <MoreMenu>
                        <MenuItem onClick={onBack}>Rename</MenuItem>
                        <MenuItem onClick={onBack}>Move to engagement…</MenuItem>
                        <MenuItem onClick={onBack}>Archive</MenuItem>
                    </MoreMenu>
                </div>
            }
        >
            <div className="mb-6 flex flex-wrap items-center justify-between gap-3 text-sm">
                <TextButton onClick={onBack}>Back to NurseHub</TextButton>
                <span className="flex items-center gap-2 text-ink-3">
                    Sample stage
                    <SegmentedControl label="Sample stage" value={stage} onChange={setStage} options={STAGES} />
                </span>
            </div>

            <Progress stage={stage} />

            <Callout tone={next.tone} title={next.title} className="my-6">
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <p>{next.text}</p>
                    <Button onClick={() => stage === 'review' && go('c22')}>{next.action}</Button>
                </div>
            </Callout>

            <div className="grid items-start gap-6 lg:grid-cols-3">
                <div className="space-y-4 lg:order-2">
                    <Card title="Headlines">
                        <DetailList
                            items={HEADLINES.map((each) => ({
                                label: each.label,
                                value: (
                                    <>
                                        {each.from ? (
                                            <TextButton onClick={() => go(each.from)} className="text-left">
                                                {each.value}
                                            </TextButton>
                                        ) : (
                                            each.value
                                        )}
                                        {each.was && <span className="block text-xs text-ink-3">2025: {each.was}</span>}
                                    </>
                                ),
                            }))}
                        />
                    </Card>
                    <Card title="People">
                        <DetailList items={people[stage]} />
                    </Card>
                    <Card title="Compared with 2025">
                        <p className="text-sm">3 sections changed, none added or removed.</p>
                        <p className="mt-2 flex flex-wrap gap-4 text-sm">
                            <TextButton onClick={() => setShowChanges(!showChanges)}>
                                {showChanges ? 'Hide changes' : 'Show changes'}
                            </TextButton>
                            <TextButton>Download redline</TextButton>
                        </p>
                    </Card>
                    <Card title="Versions" muted>
                        <p className="text-sm text-ink-2">
                            {stage === 'draft' ? 'Not published yet. Saved 2 minutes ago.' : 'Version 1.0, December 20'}
                        </p>
                        <p className="mt-2 text-sm">
                            <TextButton>History</TextButton>
                        </p>
                    </Card>
                </div>

                <section aria-label="Agreement" className="rounded-lg border border-line bg-surface p-6 lg:col-span-2">
                    <div className="mb-4 flex flex-wrap items-center justify-between gap-3 text-sm text-ink-3">
                        <span>{locked ? 'Signed text can’t be edited.' : 'Click a section to edit it.'}</span>
                        <TextButton onClick={() => setShowChanges(!showChanges)}>
                            {showChanges ? 'Hide changes from 2025' : 'Show changes from 2025'}
                        </TextButton>
                    </div>
                    <div className="space-y-3">
                        {clauses.map((clause) => (
                            <ClauseRow
                                key={clause.id}
                                clause={clause}
                                editing={editing === clause.id}
                                locked={locked}
                                showChanges={showChanges}
                                showComment={stage === 'review'}
                                onEdit={() => setEditing(clause.id)}
                                onDone={(text) => {
                                    setClauses(
                                        clauses.map((each) => (each.id === clause.id ? { ...each, text } : each)),
                                    );
                                    setEditing(null);
                                }}
                            />
                        ))}
                    </div>
                </section>
            </div>
        </Page>
    );
}

/** (ai) Where the agreement is on its way from draft to in effect. */
function Progress({ stage }: { stage: Stage }) {
    const at = STAGES.findIndex((each) => each.value === stage);

    return (
        <ol aria-label="Progress" className="grid grid-cols-4 gap-2 text-sm">
            {STAGES.map((each, index) => (
                <li
                    key={each.value}
                    aria-current={index === at ? 'step' : undefined}
                    className={`border-t-4 pt-2 ${index <= at ? 'border-accent' : 'border-line'} ${index === at ? 'font-semibold text-ink' : 'text-ink-3'}`}
                >
                    {index < at && <span aria-hidden>✓ </span>}
                    {each.label}
                </li>
            ))}
        </ol>
    );
}

function ClauseRow({
    clause,
    editing,
    locked,
    showChanges,
    showComment,
    onEdit,
    onDone,
}: {
    clause: Clause;
    editing: boolean;
    locked: boolean;
    showChanges: boolean;
    showComment: boolean;
    onEdit: () => void;
    onDone: (text: string) => void;
}) {
    const [text, setText] = useState(clause.text);
    if (editing) {
        return (
            <div id={clause.id} className="space-y-2 rounded-md bg-accent-soft p-3">
                <TextArea
                    label={`Section ${clause.number}`}
                    value={text}
                    rows={3}
                    onChange={(event) => setText(event.target.value)}
                />
                <Button onClick={() => onDone(text)}>Done</Button>
            </div>
        );
    }
    const editable = !locked && clause.text !== '';

    return (
        <div id={clause.id} className={clause.depth > 0 ? 'pl-6' : 'pt-2'}>
            <div
                className={`flex gap-2 rounded-md px-2 py-1 leading-relaxed ${editable ? 'cursor-text hover:bg-surface-muted' : ''}`}
                onClick={editable ? onEdit : undefined}
            >
                <span className="font-semibold">{clause.number}</span>
                {clause.heading && <span className="font-semibold">{clause.heading}.</span>}
                {showChanges && clause.changed && text === CLAUSES.find((each) => each.id === clause.id)?.text ? (
                    <WordDiff words={clause.changed} />
                ) : (
                    clause.text
                )}
            </div>
            {showComment && clause.comment && (
                <div className="mt-2 ml-2 rounded-md border border-warning-line bg-warning-soft p-3 text-sm">
                    <p className="font-medium">{clause.comment.by}</p>
                    <p>{clause.comment.text}</p>
                    <p className="mt-2 flex gap-4">
                        <TextButton onClick={onEdit}>Change the section</TextButton>
                        <TextButton>Reply</TextButton>
                    </p>
                </div>
            )}
        </div>
    );
}
