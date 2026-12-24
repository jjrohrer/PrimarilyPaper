import { Form } from '@inertiajs/react';

import { Modal, ModalButtons, TextField } from '../ui';

/** (ai) "Consulting Services Agreement" → "Consulting Services Agreement 2026", so the two don't share a name in lists;
 * a year already in the name is replaced with this one. */
function withYear(title: string) {
    const year = String(new Date().getFullYear());
    return /\b(19|20)\d{2}\b/.test(title) ? title.replace(/\b(19|20)\d{2}\b/, year) : `${title} ${year}`;
}

/**
 * (ai) Starts a new agreement as a copy of this one (the next contract with the same client). The copy keeps the
 * engagement and remembers its source, so the two can be compared.
 */
export function CopyModal({
    agreement,
    open,
    onClose,
}: {
    agreement: { id: string; title: string } | null;
    open: boolean;
    onClose: () => void;
}) {
    return (
        <Modal open={open} onClose={onClose} title="Start a new agreement from this">
            {agreement && (
                <Form
                    action={`/agreements/${agreement.id}/copies`}
                    method="post"
                    onSuccess={onClose}
                    className="space-y-4"
                >
                    {({ errors, processing }) => (
                        <>
                            <p className="text-sm text-ink-2">
                                Copies the newest published version of “{agreement.title}” into a new agreement in the
                                same engagement. The original stays as it is.
                            </p>
                            <TextField
                                label="Name of the new agreement"
                                name="name"
                                defaultValue={withYear(agreement.title)}
                                hint="How it's listed. The text is copied unchanged, title line included."
                                required
                                error={errors.name}
                            />
                            <ModalButtons processing={processing} onCancel={onClose} label="Start" />
                        </>
                    )}
                </Form>
            )}
        </Modal>
    );
}
