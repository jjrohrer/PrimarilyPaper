import { Link } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';

import {
    AddButton,
    ExternalLink,
    StickyNote,
    AskAi,
    MenuItem,
    Radio,
    RadioCard,
    Select,
    ToolButton,
    AuthCard,
    Badge,
    Callout,
    Checkbox,
    CopyBox,
    EmptyState,
    SignatureLine,
    SlideOver,
    TextButton,
    Toast,
    BlankFields,
    Button,
    Card,
    ConfirmModal,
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
    AgreementTable,
    Table,
    TextField,
    VerifiedBadge,
    DefinedTerm,
    LinkButton,
    TextArea,
    FileDrop,
    FoldedFingerprint,
    ImpersonationBanner,
    MoreMenu,
    WordDiff,
    Wordmark,
    WorkspaceBar,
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
                    Edit…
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

function SlideOverDemo() {
    const [showing, setShowing] = useState(false);
    return (
        <>
            <Button variant="secondary" onClick={() => setShowing(true)}>
                Open a panel
            </Button>
            <SlideOver open={showing} onClose={() => setShowing(false)} eyebrow="Section 2.2" title="Version history">
                <p className="text-sm text-ink-2">Each change to this section, newest first.</p>
            </SlideOver>
        </>
    );
}

function ProcessingDemo() {
    const [busy, setBusy] = useState(false);
    return (
        <Button
            processing={busy}
            onClick={() => {
                setBusy(true);
                window.setTimeout(() => setBusy(false), 1500);
            }}
        >
            {busy ? 'Sending…' : 'Send for signature'}
        </Button>
    );
}

function Entry({ name, use, children }: { name: string; use: string; children: ReactNode }) {
    return (
        <div className="grid gap-4 border-b border-line-soft py-6 md:grid-cols-[14rem_minmax(0,1fr)]">
            <div>
                <h2 className="font-mono text-sm font-semibold">{`<${name}>`}</h2>
                <p className="mt-1 text-sm text-ink-2">{use}</p>
            </div>
            <div className="min-w-0">{children}</div>
        </div>
    );
}

/** (ai) Every reusable component with sample data. Screens are built from these, never from one-off styles. */
export default function Showcase({ fingerprint }: { fingerprint: Fingerprint }) {
    return (
        <Page eyebrow="Admin" title="Design language">
            <p className="max-w-2xl text-ink-2">
                Components live in <code className="font-mono text-sm">resources/js/ui</code>. Add a component here when
                you add it there. The rules behind them are in{' '}
                <code className="font-mono text-sm">docs/design-playbook.md</code>. Try the{' '}
                <Link href="/admin/ui/editor" className="underline">
                    block editor mockup
                </Link>{' '}
                or the{' '}
                <Link href="/admin/ui/agreement-home" className="underline">
                    engagement and agreement page mockup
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
                <p className="text-sm text-ink-2">This page itself.</p>
            </Entry>
            <Entry
                name="LinkButton"
                use="A link styled as a Button, for actions that open another page. Large is for the home page's calls to action only."
            >
                <div className="flex flex-wrap items-center gap-2">
                    <LinkButton href="/admin/ui">Create an account</LinkButton>
                    <LinkButton href="/admin/ui" variant="secondary">
                        Sign in
                    </LinkButton>
                    <LinkButton href="/admin/ui" size="large">
                        Start an agreement
                    </LinkButton>
                </div>
            </Entry>
            <Entry
                name="ImpersonationBanner"
                use="Across the top of every page while an admin is using the app as someone else. The app adds it."
            >
                <ImpersonationBanner name="Sam Lee" email="sam@example.com" />
            </Entry>
            <Entry
                name="WorkspaceBar"
                use="Under the navigation while working in an engagement: which one, and the way out. Page adds it."
            >
                <div className="space-y-3">
                    <WorkspaceBar engagement={{ id: 'sample', name: 'Acme Corp' }} />
                    <WorkspaceBar engagement={null} />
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
            <Entry
                name="TextField"
                use="A labelled input with its validation error underneath. Password managers and autofill stay out unless autoComplete names a real token (account pages only)."
            >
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
            <Entry
                name="AgreementTable"
                use="A table that is part of an agreement (a fee schedule). Stored as text, a line per row."
            >
                <AgreementTable text={'Role | Hourly rate\nPrincipal consultant | $225\nAnalyst | $120'} />
            </Entry>
            <Entry name="Table" use="Plain data tables. Scrolls sideways on phones instead of squashing.">
                <Table head={['Name', 'Role']}>
                    <tr>
                        <td className="px-3 py-2">Taylor</td>
                        <td className="px-3 py-2">owner</td>
                    </tr>
                </Table>
            </Entry>
            <Entry
                name="SessionTimer"
                use="Page shows it for a signed-in viewer: two minutes before an idle session ends, a dialog offers Stay signed in; once it has ended, Sign in again. Call touchSession() after a plain fetch to the app (autosave) so it counts as activity."
            >
                <p className="text-sm text-ink-2">Appears only near the end of an idle session.</p>
            </Entry>
            <Entry name="AuthCard" use="The frame for signed-out screens (sign in, sign up, reset password).">
                <p className="text-sm text-ink-2">See /login.</p>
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
                name="ConfirmModal"
                use="Asks before something destructive or hard to undo (remove a Change, roll back). Never the browser's confirm() box. Focus starts on Cancel."
            >
                <ConfirmDemo />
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
                        <span className="font-medium text-ink">Drop a PDF here</span>
                        <span className="text-ink-3">or click to choose one</span>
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
                use="A row's less-used actions folded behind “More ▾”, so the row shows only what a newcomer needs. Three dots (kebab) beside other buttons."
            >
                <p className="space-x-4">
                    <span className="font-medium underline">Edit</span>
                    <span className="underline">Versions</span>
                    <MoreMenu>
                        <MenuItem>Rename…</MenuItem>
                        <MenuItem>Archive…</MenuItem>
                    </MoreMenu>
                    <MoreMenu kebab label="More actions">
                        <MenuItem>Rename…</MenuItem>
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
            <Entry
                name="Button"
                use="Variants: primary (one per screen), secondary, quiet (Cancel, dismissals), danger. Processing disables it and shows a spinner."
            >
                <div className="flex flex-wrap items-center gap-3">
                    <Button>Send for signature</Button>
                    <Button variant="secondary">Add a signer</Button>
                    <Button variant="quiet">Cancel</Button>
                    <Button variant="danger">Archive agreement</Button>
                    <ProcessingDemo />
                </div>
            </Entry>
            <Entry
                name="TextButton"
                use="A small action in a row or sentence, drawn as underlined text. With href it is a link."
            >
                <p className="flex flex-wrap gap-4 text-sm">
                    <TextButton>Send a reminder</TextButton>
                    <TextButton href="/agreements">Show all</TextButton>
                    <TextButton tone="danger">Remove</TextButton>
                </p>
            </Entry>
            <Entry
                name="Checkbox"
                use="A checkbox and its label on one line. Consent boxes are never ticked in advance."
            >
                <Checkbox name="sample_read" label="I have read version 1.1 of this agreement" />
                <Checkbox
                    name="sample_blank"
                    className="mt-3"
                    label="Send with these fields blank"
                    hint="Purpose and Governing law are blank on the Cover Page."
                />
            </Entry>
            <Entry
                name="Callout"
                use="Answers a question and says what to do next. Tones: success, warning, danger, info, neutral."
            >
                <div className="space-y-3">
                    <Callout tone="success" title="Genuine: this matches version 1.1 signed by both parties.">
                        <p>The fingerprint of the copy matches the signed record.</p>
                    </Callout>
                    <Callout tone="warning" title="Look closer: this text differs from every signed version." />
                    <Callout tone="danger" title="Don't rely on this copy." />
                    <Callout tone="info" title="Counsel can review before you sign." />
                    <Callout title="We don't have a record of this text." />
                </div>
            </Entry>
            <Entry name="Radio" use="One of a few choices in a list, laid out like Checkbox.">
                <div className="space-y-1">
                    <Radio
                        name="sample_bump"
                        value="minor"
                        defaultChecked
                        label="Minor"
                        hint="(1.1, 1.2…): incremental changes."
                    />
                    <Radio name="sample_bump" value="major" label="Major" hint="(2.0): a new baseline." />
                </div>
            </Entry>
            <Entry name="RadioCard" use="A few choices side by side, each with a line saying what it means.">
                <div className="grid max-w-2xl gap-2 sm:grid-cols-3">
                    <RadioCard
                        name="sample_effect"
                        value="replaces"
                        defaultChecked
                        title="Replaces it"
                        hint="New words instead."
                    />
                    <RadioCard name="sample_effect" value="adds" title="Adds to it" hint="Extra words after it." />
                    <RadioCard name="sample_effect" value="removes" title="Removes it" hint="It no longer applies." />
                </div>
            </Entry>
            <Entry name="Select" use="A labelled drop-down. `compact` sits inline in a row of text.">
                <div className="max-w-md space-y-3">
                    <Select label="Which section of the Standard Terms?" defaultValue="">
                        <option value="">Choose a section…</option>
                        <option value="3">3. Confidentiality</option>
                    </Select>
                    <p className="text-sm">
                        Compare with{' '}
                        <Select label="Compare with" labelHidden compact defaultValue="1.0">
                            <option value="1.0">1.0</option>
                        </Select>
                    </p>
                </div>
            </Entry>
            <Entry
                name="MenuItem"
                use="One choice in a menu or suggestion list. Danger for Delete; a shortcut on the right."
            >
                <div className="w-64 rounded-md border border-line bg-surface py-1 text-sm shadow-pop">
                    <MenuItem shortcut="⌘↑">Move up</MenuItem>
                    <MenuItem active>Indent</MenuItem>
                    <MenuItem tone="danger">Delete</MenuItem>
                </div>
            </Entry>
            <Entry
                name="ToolButton"
                use="A small control on an editing surface: drag handle, history, Save and Cancel."
            >
                <p className="flex gap-3">
                    <ToolButton tone="quiet">⋮⋮</ToolButton>
                    <ToolButton tone="strong">Save</ToolButton>
                    <ToolButton>Cancel</ToolButton>
                    <ToolButton tone="danger">✕</ToolButton>
                </p>
            </Entry>
            <Entry name="AddButton" use="The dashed row at the end of a list that adds one more.">
                <AddButton>Add change</AddButton>
            </Entry>
            <Entry
                name="StickyNote"
                use="A reviewer's note beside the text, in the explainer pictures. Click to highlight."
            >
                <StickyNote chosen={false} onClick={() => {}}>
                    <span className="block font-semibold">§4 Term</span>
                    Three years is longer than the MNDA.
                </StickyNote>
            </Entry>
            <Entry
                name="ExternalLink"
                use="A link to another site, in a new tab; it says so with ↗ and to screen readers."
            >
                <p className="text-sm">
                    Published at <ExternalLink href="https://commonpaper.com">commonpaper.com</ExternalLink>
                </p>
            </Entry>
            <Entry name="EmptyState" use="What an empty list shows, and the one action that fills it.">
                <EmptyState title="No agreements yet" action={<Button>New agreement</Button>}>
                    Agreements your team drafts or is sent appear here.
                </EmptyState>
            </Entry>
            <Entry name="SignatureLine" use="A typed signature in serif italic, in signature ink, on a rule.">
                <div className="grid max-w-xl gap-8 sm:grid-cols-2">
                    <SignatureLine state="signed" name="Sam Rivera" />
                    <SignatureLine state="pending" />
                </div>
            </Entry>
            <Entry
                name="Toast"
                use="The note after an action, at the top right under the app bar. Success fades after 4 s, warnings after 8 s."
            >
                <div className="space-y-2">
                    <Toast sample={{ text: 'Archived.', tone: 'success' }} />
                    <Toast sample={{ text: 'Too many attempts. Try again in a minute.', tone: 'warning' }} />
                </div>
            </Entry>
            <Entry name="SlideOver" use="A panel from the right for detail one step away (a section's history).">
                <SlideOverDemo />
            </Entry>
            <Entry name="CopyBox" use="Text to copy exactly, such as a command or a hash.">
                <CopyBox text="shasum -a 256 agreement.txt" />
            </Entry>
            <Entry name="AskAi" use="Instructions for running a review or suggestions with your own AI tool.">
                <AskAi title="Ask your AI to review" task="review" />
            </Entry>
            <Entry name="AuthCard" use="The frame for sign-in, sign-up and password pages.">
                <div className="max-h-96 overflow-auto rounded-lg border border-line">
                    <AuthCard title="Sign in" footer="New here? Create an account" sample>
                        <TextField label="Email" name="sample_email" type="email" />
                    </AuthCard>
                </div>
            </Entry>
        </Page>
    );
}

function ConfirmDemo() {
    const [open, setOpen] = useState(false);
    return (
        <>
            <Button variant="secondary" onClick={() => setOpen(true)}>
                Remove Change 2…
            </Button>
            <ConfirmModal
                open={open}
                title="Remove Change 2?"
                confirm="Remove Change 2"
                danger
                onCancel={() => setOpen(false)}
                onConfirm={() => setOpen(false)}
            >
                Its text is deleted from the draft, and Section 7 applies as published again.
            </ConfirmModal>
        </>
    );
}
