import { Form } from '@inertiajs/react';
import { useState } from 'react';

import { Badge, Card, jumpTo, Modal, ModalButtons, TextField } from '../ui';

/** (ai) One defined-term warning from the server (`documents::terms::TermIssueDto`). */
export interface TermIssue {
    kind: 'undefined' | 'lowercase' | 'unused';
    term: string;
    section_id: string;
    reference: string | null;
    message: string;
}

/** (ai) A term the agreement defines in its own text (`documents::terms::DefinedTermDto`). */
export interface DefinedTerm {
    term: string;
    section_id: string;
    reference: string | null;
    uses: number;
}

/** (ai) What renaming needs: where to post, the version it starts from, and what to do with the saved result. */
export interface Renaming {
    agreement: string;
    base: string;
    /** (ai) False while a change is still saving, so a rename never starts from a stale version. */
    ready: boolean;
    onRenamed: (page: { props: Record<string, unknown> }) => void;
}

const badge: Record<TermIssue['kind'], { tone: 'info' | 'concern'; label: string }> = {
    undefined: { tone: 'concern', label: 'Not defined' },
    lowercase: { tone: 'concern', label: 'Lowercase' },
    unused: { tone: 'info', label: 'Never used' },
};

/**
 * (ai) The defined-term check under the editor, refreshed with every save: terms defined but never used, written in
 * lowercase, or used but never defined. Warnings only; clicking one goes to the section it is about.
 */
export function TermIssues({
    issues,
    onStandard,
    terms,
    renaming,
}: {
    issues: TermIssue[];
    onStandard: boolean;
    terms: DefinedTerm[];
    /** (ai) Absent on standard terms: their definitions are locked, so they can't be renamed. */
    renaming?: Renaming;
}) {
    const [renamingTerm, setRenamingTerm] = useState<DefinedTerm | null>(null);

    return (
        <div className="mt-6">
            <Card
                title={
                    <span className="flex flex-wrap items-center gap-2">
                        Defined terms
                        <Badge tone={issues.length === 0 ? 'neutral' : 'concern'}>
                            {issues.length === 0 ? '✓ Nothing to check' : `${issues.length} to check`}
                        </Badge>
                    </span>
                }
            >
                <p className="text-sm text-stone-600">
                    {onStandard
                        ? 'Checks the Cover Page and your Changes against the terms the agreement defines. '
                        : ''}
                    A defined term is a quoted phrase given a meaning (&ldquo;Purpose&rdquo; means &hellip;) or a Cover
                    Page field. These are suggestions, never blockers.
                </p>
                {issues.length > 0 && (
                    <ul className="mt-3 divide-y divide-stone-200 rounded-md border border-stone-200 text-sm">
                        {issues.map((issue) => (
                            <li
                                key={`${issue.kind}-${issue.term}-${issue.section_id}`}
                                className="flex flex-wrap items-baseline gap-2 px-3 py-2"
                            >
                                <Badge tone={badge[issue.kind].tone}>{badge[issue.kind].label}</Badge>
                                <span className="flex-1">{issue.message}</span>
                                <button
                                    type="button"
                                    onClick={() => go(issue.section_id)}
                                    className="cursor-pointer text-stone-600 underline hover:text-stone-900"
                                >
                                    Go to {issue.reference ?? 'it'}
                                </button>
                            </li>
                        ))}
                    </ul>
                )}
                {renaming && terms.length > 0 && (
                    <div className="mt-4">
                        <h3 className="text-sm font-semibold">Defined here</h3>
                        <ul className="mt-2 flex flex-wrap gap-2 text-sm">
                            {terms.map((term) => (
                                <li
                                    key={term.term}
                                    className="flex items-center gap-2 rounded-md border border-stone-200 px-2 py-1"
                                >
                                    <button
                                        type="button"
                                        onClick={() => go(term.section_id)}
                                        className="cursor-pointer hover:underline"
                                        title={`Defined in ${term.reference ?? 'this agreement'}`}
                                    >
                                        &ldquo;{term.term}&rdquo;
                                    </button>
                                    <span className="text-xs text-stone-500">
                                        {term.uses} use{term.uses === 1 ? '' : 's'}
                                    </span>
                                    <button
                                        type="button"
                                        disabled={!renaming.ready}
                                        onClick={() => setRenamingTerm(term)}
                                        className="cursor-pointer text-xs text-stone-600 underline hover:text-stone-900 disabled:cursor-wait disabled:opacity-50"
                                    >
                                        Rename
                                    </button>
                                </li>
                            ))}
                        </ul>
                    </div>
                )}
            </Card>
            {renaming && renamingTerm && (
                <RenameDialog renaming={renaming} term={renamingTerm} onClose={() => setRenamingTerm(null)} />
            )}
        </div>
    );
}

/** (ai) Renames a term in its definition and every use (plurals and possessives too), as one new draft. */
function RenameDialog({ renaming, term, onClose }: { renaming: Renaming; term: DefinedTerm; onClose: () => void }) {
    return (
        <Modal open onClose={onClose} title={`Rename “${term.term}”`}>
            <Form
                action={`/agreements/${renaming.agreement}/term-renames`}
                method="post"
                options={{ preserveScroll: true, preserveState: true }}
                onSuccess={(page) => {
                    renaming.onRenamed(page);
                    onClose();
                }}
                className="space-y-4"
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="base_version_id" value={renaming.base} />
                        <input type="hidden" name="from" value={term.term} />
                        <TextField
                            label="New name"
                            name="to"
                            defaultValue={term.term}
                            required
                            autoComplete="off"
                            error={errors.to}
                        />
                        <p className="text-xs text-stone-500">
                            Changes its definition and its {term.uses} use{term.uses === 1 ? '' : 's'}, including
                            plurals and possessives, as one draft that each section&apos;s history shows. Lowercase
                            words are left alone.
                        </p>
                        <ModalButtons processing={processing} onCancel={onClose} label="Rename everywhere" />
                    </>
                )}
            </Form>
        </Modal>
    );
}

/** (ai) Clauses answer to `jumpTo`; Cover Page fields and Changes have their own ids in their panels. */
function go(id: string) {
    if (document.getElementById(`block-${id}`)) return jumpTo(id);
    const element = document.getElementById(`change-${id}`) ?? document.getElementById(`field-${id}`);
    element?.scrollIntoView({ behavior: 'smooth', block: 'center' });
    element?.focus();
}
