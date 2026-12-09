import { Link } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import {
    Badge,
    BlankFields,
    Button,
    Card,
    CheckCopyLink,
    ClauseText,
    HashFingerprint,
    Page,
    DetailList,
    Modal,
    ModalButtons,
    SectionRef,
    SegmentedControl,
    SiteFooter,
    StatusBanner,
    Table,
    TextField,
    VerifiedBadge,
    DefinedTerm,
    LinkButton,
    TextArea,
    FileDrop,
    FoldedFingerprint,
    MoreMenu,
    WordDiff,
    Wordmark,
} from '../../../ui';
import type { Fingerprint, Section } from '../../../ui';

// (ai) The home page's sample clause and its SHA-256, so the badge's three states show for real.
const SAMPLE_CLAUSE = "Each party will keep the other party's Confidential Information confidential.";
const SAMPLE_CLAUSE_HASH = 'cba5f674c4dcc45a914499c8c5837a4939987cc8c9dbf5c064f748b0b4f4e89f';

const sampleClause: Section = {
    id: 'sample',
    kind: 'clause',
    depth: 2,
    parent_id: null,
    label: '2.2',
    reference: 'Section 2.2',
    heading: null,
    text: 'AI Output is treated as Confidential Information under Section 3.',
    spans: [
        { type: 'text', text: 'AI Output is treated as Confidential Information under ' },
        { type: 'ref', target: 'confidentiality', label: 'Section 3' },
        { type: 'text', text: '.' },
    ],
};

function ViewThenEdit() {
    const [open, setOpen] = useState(false);
    return (
        <Card
            title="Your details"
            action={
                <Button variant="secondary" onClick={() => setOpen(true)}>
                    Edit
                </Button>
            }
        >
            <DetailList
                items={[
                    { label: 'Name', value: 'Sam Rivera' },
                    { label: 'Email', value: 'sam@example.com' },
                ]}
            />
            <Modal open={open} onClose={() => setOpen(false)} title="Edit your details">
                <form
                    className="space-y-4"
                    onSubmit={(event) => {
                        event.preventDefault();
                        setOpen(false);
                    }}
                >
                    <TextField label="Name" name="name" defaultValue="Sam Rivera" />
                    <ModalButtons processing={false} onCancel={() => setOpen(false)} label="Save" />
                </form>
            </Modal>
        </Card>
    );
}

function SegmentedDemo() {
    const [view, setView] = useState<'editor' | 'printout'>('editor');
    return (
        <SegmentedControl
            label="View"
            value={view}
            onChange={setView}
            options={[
                { value: 'editor', label: 'Editor' },
                { value: 'printout', label: 'Printout' },
            ]}
        />
    );
}

function Entry({ name, use, children }: { name: string; use: string; children: ReactNode }) {
    return (
        <div className="grid gap-4 border-b border-stone-200 py-6 md:grid-cols-[14rem_minmax(0,1fr)]">
            <div>
                <h2 className="font-mono text-sm font-semibold">{`<${name}>`}</h2>
                <p className="mt-1 text-sm text-stone-600">{use}</p>
            </div>
            <div className="min-w-0">{children}</div>
        </div>
    );
}

/** (ai) Every reusable component with sample data. Screens are built from these, never from one-off styles. */
export default function Showcase({ fingerprint }: { fingerprint: Fingerprint }) {
    return (
        <Page eyebrow="Admin" title="Design language">
            <p className="max-w-2xl text-stone-600">
                Components live in <code className="font-mono text-sm">resources/js/ui</code>. Add a component here when
                you add it there. The rules behind them are in{' '}
                <code className="font-mono text-sm">docs/design-playbook.md</code>. Try the{' '}
                <Link href="/admin/ui/editor" className="underline">
                    block editor mockup
                </Link>{' '}
                or the{' '}
                <Link href="/admin/ui/agreement" className="underline">
                    agreement-on-standard-terms mockup
                </Link>{' '}
                (and its{' '}
                <Link href="/admin/ui/explainers" className="underline">
                    explainer concepts
                </Link>
                ) , or see every{' '}
                <Link href="/admin/ui/mail" className="underline">
                    email the app sends
                </Link>
                .
            </p>

            <Entry name="Page" use="The frame for every screen: title, optional eyebrow, optional aside.">
                <p className="text-sm text-stone-600">This page itself.</p>
            </Entry>
            <Entry
                name="Button"
                use="The only button. Primary for the one main action on a screen; danger for destructive ones."
            >
                <div className="flex flex-wrap gap-2">
                    <Button>Save</Button>
                    <Button variant="secondary">Cancel</Button>
                    <Button variant="danger">Disable</Button>
                </div>
            </Entry>
            <Entry name="LinkButton" use="A link styled as a Button, for actions that open another page.">
                <div className="flex flex-wrap gap-2">
                    <LinkButton href="/admin/ui">Create an account</LinkButton>
                    <LinkButton href="/admin/ui" variant="secondary">
                        Sign in
                    </LinkButton>
                </div>
            </Entry>
            <Entry
                name="Wordmark"
                use="The product name, linking home. Large on signed-out screens, small in the app bar."
            >
                <div className="flex flex-wrap items-center gap-6">
                    <Wordmark size="large" />
                    <Wordmark />
                </div>
            </Entry>
            <Entry name="TextField" use="A labelled input with its validation error underneath.">
                <div className="grid max-w-md gap-3">
                    <TextField label="Email" name="sample_email" defaultValue="taylor@example.com" />
                    <TextField
                        label="Password"
                        name="sample_password"
                        type="password"
                        error="These credentials do not match our records."
                    />
                </div>
            </Entry>
            <Entry
                name="StatusBanner"
                use="A one-line confirmation after an action. Page and AuthCard show it automatically."
            >
                <StatusBanner message="Profile saved." />
                <StatusBanner message="Too many attempts. Please wait 18 seconds and try again." tone="warning" />
            </Entry>
            <Entry name="Table" use="Plain data tables. Scrolls sideways on phones instead of squashing.">
                <Table head={['Name', 'Role']}>
                    <tr>
                        <td className="px-3 py-2">Taylor</td>
                        <td className="px-3 py-2">owner</td>
                    </tr>
                </Table>
            </Entry>
            <Entry name="AuthCard" use="The frame for signed-out screens (sign in, sign up, reset password).">
                <p className="text-sm text-stone-600">See /login.</p>
            </Entry>
            <Entry name="Card" use="A bordered panel. Use muted for empty or secondary states.">
                <div className="grid gap-3 sm:grid-cols-2">
                    <Card title="claude-opus-5-5">Reasonable, but the retention limit is loose.</Card>
                    <Card title="No reviews yet" muted>
                        Ask an AI to review this agreement.
                    </Card>
                </div>
            </Entry>
            <Entry
                name="DetailList + Modal"
                use="Settings pages: data shown read-only, with Edit opening the form in a Modal (ModalButtons at the foot)."
            >
                <ViewThenEdit />
            </Entry>
            <Entry
                name="SegmentedControl"
                use="Views where exactly one is chosen (Editor / Printout). One control, the choice raised; not two buttons."
            >
                <SegmentedDemo />
            </Entry>
            <Entry name="Badge" use="Small labels. Severity tones are the only colors with meaning.">
                <div className="flex flex-wrap gap-2">
                    <Badge>neutral</Badge>
                    <Badge tone="info">info</Badge>
                    <Badge tone="concern">concern</Badge>
                    <Badge tone="blocker">blocker</Badge>
                </div>
            </Entry>
            <Entry name="WordDiff" use="A rewording: removed words struck through, added words underlined.">
                <WordDiff
                    words={[
                        { change: 'same', text: 'Each party will' },
                        { change: 'removed', text: 'use reasonable efforts to' },
                        { change: 'added', text: 'take reasonable steps to' },
                        { change: 'same', text: 'protect Confidential Information.' },
                    ]}
                />
            </Entry>
            <Entry
                name="FileDrop"
                use="Drop a file here or click to choose one. Read in the browser: nothing is uploaded unless the page does so."
            >
                <div className="max-w-md">
                    <FileDrop accept=".pdf,application/pdf" onFile={() => undefined}>
                        <span className="font-medium text-stone-800">Drop a PDF here</span>
                        <span className="text-stone-500">or click to choose one</span>
                    </FileDrop>
                </div>
            </Entry>
            <Entry
                name="BlankFields"
                use="Before publishing or sending: lists blank Cover Page fields; the button waits for the checkbox."
            >
                <BlankFields fields={['Party 2 Notice Address']} confirmed={false} onConfirm={() => undefined} />
            </Entry>
            <Entry
                name="CheckCopyLink"
                use="The pointer to the public checker (/verify) on Agreements and the Inbox. The home page has it in the top bar."
            >
                <CheckCopyLink />
            </Entry>
            <Entry
                name="SiteFooter"
                use="The footer on public pages: copyright, Terms, Privacy, Contact, Verify, source."
            >
                <SiteFooter />
            </Entry>
            <Entry
                name="VerifiedBadge"
                use="Rehashes the text in the browser each time it's shown and compares it with the recorded fingerprint. Hover or tap for details."
            >
                <p className="flex flex-wrap gap-3">
                    <VerifiedBadge fingerprint={{ ...fingerprint, hash: SAMPLE_CLAUSE_HASH, text: SAMPLE_CLAUSE }} />
                    <VerifiedBadge
                        fingerprint={{ ...fingerprint, hash: SAMPLE_CLAUSE_HASH, text: 'An altered clause.' }}
                    />
                    <VerifiedBadge fingerprint={fingerprint} />
                </p>
            </Entry>
            <Entry
                name="FoldedFingerprint"
                use="The fingerprint behind a one-line summary, where it's reference rather than the point of the page."
            >
                <FoldedFingerprint fingerprint={fingerprint} />
            </Entry>
            <Entry
                name="MoreMenu"
                use="A row's less-used actions folded behind “More ▾”, so the row shows only what a newcomer needs."
            >
                <p className="space-x-4">
                    <span className="font-medium underline">Edit</span>
                    <span className="underline">Versions</span>
                    <MoreMenu>
                        <button type="button">Rename</button>
                        <button type="button">Archive</button>
                    </MoreMenu>
                </p>
            </Entry>
            <Entry name="TextArea" use="A labelled multi-line input, for comments.">
                <div className="max-w-md">
                    <TextArea label="Comment" name="sample_comment" defaultValue="Why move 4.2 before 4.1?" />
                </div>
            </Entry>
            <Entry
                name="DefinedTerm"
                use="A use of a defined term: medium weight, soft blue, dotted underline. Expands its definition; plain on paper."
            >
                <p>
                    Process it only for the <DefinedTerm>Purpose</DefinedTerm>.
                </p>
            </Entry>
            <Entry name="SectionRef" use="A reference to another clause. Stored by block id; the number is computed.">
                <p>
                    See <SectionRef target="confidentiality" label="Section 3" /> for details.
                </p>
            </Entry>
            <Entry name="ClauseText" use="A clause as it reads on screen, with references as links.">
                <ClauseText section={sampleClause} />
            </Entry>
            <Entry
                name="HashFingerprint"
                use="On screen: the verified badge and the hash. On paper (the printout): also the color strip and randomart."
            >
                <HashFingerprint fingerprint={fingerprint} />
                <div className="mt-4">
                    <HashFingerprint fingerprint={fingerprint} paper />
                </div>
            </Entry>
        </Page>
    );
}
